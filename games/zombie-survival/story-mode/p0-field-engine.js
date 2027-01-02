// Deterministic 60 Hz sustained-task controller for Second Bell Phases 4–10 (M13–M40).
// Enforces start -> input -> interruption -> recovery -> completion states so no multi-step
// or timed interaction can be bypassed with a single press in valley.js.

import {
  EXCHANGE_CALL_SIGNS,
  createPumpState,
  extractorFanWindow,
  firePumpPulse,
  mirrorAligned,
  pressRollerNoise,
} from './phase4-5-field.js';
import {
  PRE_CUT_DIRECTIVE,
  SIX_MISSING_SECONDS_TICKS,
  counterweightCycle,
  floodWalkwayStatus,
  spliceTapeOrder,
  warehouseRowLight,
} from './phase6-7-field.js';
import {
  TOTAL_RESIDENTS,
  arriveGroup,
  bowlHornStatus,
  createGroupTransferState,
  resolveSeatConflict,
} from './phase8-9-field.js';
import {
  ERRAND_STEPS_BY_BRANCH,
  buildSharedEndingTimeline,
  createCableLoadState,
  stepCableLoad,
} from './phase10-field.js';

export const SUSTAINED_TASKS = new Set([
  // Phase 4
  'press_wheel',
  'exchange_mill',
  'exchange_switch',
  'exchange_ridge',
  'ana_call',
  'tag_crate',
  'names_choice',
  // Phase 5
  'survey_mirror',
  'r05_rim',
  'cradle_balance',
  'pump_pulse1',
  'pump_pulse3',
  'extractor_fans',
  'gallery_grille',
  // Phase 6
  'cable_station_seat',
  'splice_phrase',
  'gauge_shadows',
  'infirmary_supplies',
  'model_town',
  // Phase 7
  'pressure_flags',
  'slack_counterweight',
  'seal_bypass',
  'warehouse_lights',
  'furnace_islands',
  'casting_pit',
  // Phase 8
  'clear_steam_walls',
  'hearing_testimony',
  'decoy_crossing',
  'number_48_beds',
  // Phase 9
  'carry_volunteer',
  'cut_three_snags',
  'divert_heat_outlet',
  'three_horns_r09',
  'parallel_walkways',
  'count_twenty_four',
  // Phase 10
  'ballast_test_drums',
  'valve_hall_isolate',
  'speaker_order_answers',
  'relay_master_loop',
  'interrupt_bowl_call',
  'disconnect_lev_voice',
  'personal_errand',
  'hook_and_two_taps',
]);

export function isSustainedTask(stopId) {
  return SUSTAINED_TASKS.has(stopId);
}

export function createTaskState(stopId, context = {}) {
  switch (stopId) {
    case 'press_wheel':
      return { id: stopId, started: false, pressStopped: false, noise: pressRollerNoise(false), negativeSaved: false, ready: false };
    case 'exchange_mill':
    case 'exchange_switch':
    case 'exchange_ridge':
      return { id: stopId, started: false, callSign: EXCHANGE_CALL_SIGNS[{ exchange_mill: 0, exchange_switch: 1, exchange_ridge: 2 }[stopId]], dropped: false, patched: false, ready: false };
    case 'ana_call':
      return { id: stopId, started: false, holdTicks: 0, requiredTicks: 120, questionAsked: false, dropped: false, ready: false };
    case 'tag_crate':
      return { id: stopId, started: false, route: null, receiptIssued: false, ready: false };
    case 'names_choice':
      return { id: stopId, started: false, namesRead: 0, totalNames: 24, trayHandled: false, ready: false };
    case 'survey_mirror':
    case 'r05_rim':
      return { id: stopId, started: false, angleRad: 0.0, targetRad: 0.52, aligned: false, ready: false };
    case 'cradle_balance':
      return { id: stopId, started: false, basketsFilled: 0, required: 2, ready: false };
    case 'pump_pulse1':
      return { id: stopId, started: false, pump: createPumpState(), ready: false };
    case 'pump_pulse3':
      return { id: stopId, started: false, pump: { pulses: 1, stages: ['channel', 'nest', 'door'] }, ready: false };
    case 'extractor_fans':
      return { id: stopId, started: false, crossedSafe: false, lastSafeWindow: false, ready: false };
    case 'gallery_grille':
      return { id: stopId, started: false, tokenMatched: false, dinnerCount: 0, ready: false };
    case 'cable_station_seat':
      return { id: stopId, started: false, weightPlaced: null, recorderExposed: false, ready: false };
    case 'splice_phrase':
      return { id: stopId, started: false, strips: ['date-2', 'date-3', 'date-1'], matched: false, compareTicks: 0, directive: null, ready: false };
    case 'gauge_shadows':
      return { id: stopId, started: false, lowRead: false, highRead: false, ready: false };
    case 'infirmary_supplies':
      return { id: stopId, started: false, surgeM: context.surgeM ?? 2.2, boxesMoved: 0, usedDumbwaiter: false, ready: false };
    case 'model_town':
      return { id: stopId, started: false, upright: false, damCableExposed: false, ready: false };
    case 'pressure_flags':
      return { id: stopId, started: false, flagsCounted: 0, required: 3, ready: false };
    case 'slack_counterweight':
      return { id: stopId, started: false, crossedOnSlack: false, ready: false };
    case 'seal_bypass':
      return { id: stopId, started: false, mode: null, gatesClosed: 0, ready: false };
    case 'warehouse_lights':
      return { id: stopId, started: false, activeRow: 0, shadowRow: 2, shadowExposed: false, bellStrapCut: false, ready: false };
    case 'furnace_islands':
      return { id: stopId, started: false, mode: null, workersSafe: 0, totalWorkers: 3, ready: false };
    case 'casting_pit':
      return { id: stopId, started: false, chainSafe: true, advances: 0, recoveredCatchRail: false, ready: false };
    case 'clear_steam_walls':
      return { id: stopId, started: false, steamShut: false, wallsMoved: false, ready: false };
    case 'hearing_testimony':
      return { id: stopId, started: false, testimonyHeard: false, lampChecked: false, seatResolution: null, ready: false };
    case 'decoy_crossing':
      return { id: stopId, started: false, scouts: 0, decoyPulled: false, ready: false };
    case 'number_48_beds':
      return { id: stopId, started: false, bedsMarked: 0, target: 48, ready: false };
    case 'carry_volunteer':
      return { id: stopId, started: false, progress: 0, target: 3, dropped: false, ready: false };
    case 'cut_three_snags':
      return { id: stopId, started: false, snagsCut: 0, target: 3, ready: false };
    case 'divert_heat_outlet':
      return { id: stopId, started: false, patrolDiverted: false, flapsChecked: false, ready: false };
    case 'three_horns_r09':
      return { id: stopId, started: false, angles: [30, 15, 60], aligned: false, ready: false };
    case 'parallel_walkways':
      return { id: stopId, started: false, transfer: createGroupTransferState(context.scoutBranch ?? 'A', context.s21Outcome ?? null), ready: false };
    case 'count_twenty_four':
      return { id: stopId, started: false, counted: 0, target: TOTAL_RESIDENTS, tokenPunched: false, ready: false };
    case 'ballast_test_drums':
      return { id: stopId, started: false, drumsLoaded: 0, carSlipping: false, returnCaught: false, spareDrum: false, ready: false };
    case 'valve_hall_isolate':
      return { id: stopId, started: false, publicClosed: false, serviceClosed: false, ready: false };
    case 'speaker_order_answers':
      return { id: stopId, started: false, heard: [], order: ['Bo', 'Ana', 'Inez', 'Lev'], ready: false };
    case 'relay_master_loop':
      return { id: stopId, started: false, breathHeard: false, ready: false };
    case 'interrupt_bowl_call':
      return { id: stopId, started: false, pauseWindow: false, interrupted: false, usedDiversion: Boolean(context.m35Diversion), ready: false };
    case 'disconnect_lev_voice':
      return { id: stopId, started: false, disconnected: false, anaReplied: false, semaphoreUsed: false, ready: false };
    case 'personal_errand': {
      const branch = context.departureBranch ?? 'THE_LIST';
      const done = context.completedSteps ?? [];
      const steps = ERRAND_STEPS_BY_BRANCH[branch];
      const cable = branch === 'SECOND_BELL' ? createCableLoadState() : null;
      const loads = context.dockedLoads ?? 0;
      if (cable) for (let load = 1; load <= loads; load++) stepCableLoad(cable, load);
      const index = steps.findIndex((step, i) => !done.includes(step) && !(cable && loads && i <= loads));
      return {
        id: stopId,
        branch,
        started: false,
        cable,
        errandStep: index < 0 ? steps.length : index,
        introduced: index !== 0,
        returnHesitationDone: loads >= 2,
        clinicPowerOff: loads >= 1,
        anaLast: loads >= 3,
        arrivalBellRung: loads >= 3,
        ready: index < 0,
      };
    }
    case 'hook_and_two_taps': {
      const timeline = buildSharedEndingTimeline({
        voiceBranch: context.voiceBranch ?? 'A',
        chairBranch: context.chairBranch ?? 'A',
        waitForInez: false,
      });
      return {
        id: stopId,
        started: false,
        elapsedTicks: 0,
        totalTicks: 60 * 60,
        taps: 0,
        waitForInez: false,
        timeline,
        segment: 'memorial',
        promptsVisible: true,
        ready: false,
      };
    }
    default:
      return { id: stopId, started: true, ready: true };
  }
}

export function stepTask(task, ticks = 0) {
  if (!task || task.ready) return task;
  if (task.id === 'ana_call' && task.started && !task.dropped && task.holdTicks < task.requiredTicks) {
    task.holdTicks += 1;
    if (task.holdTicks >= task.requiredTicks && task.questionAsked) task.ready = true;
  } else if (task.id === 'extractor_fans') {
    task.lastSafeWindow = extractorFanWindow(ticks).safeToCross;
  } else if (task.id === 'slack_counterweight') {
    task.lastSafeWindow = counterweightCycle(ticks).safeToCross;
  } else if (task.id === 'splice_phrase' && task.matched && task.compareTicks < SIX_MISSING_SECONDS_TICKS) {
    task.compareTicks += 1;
    if (task.compareTicks >= SIX_MISSING_SECONDS_TICKS) task.ready = true;
  } else if (task.id === 'interrupt_bowl_call' && task.started) {
    task.pauseWindow = (ticks % 180) < 60;
  } else if (task.id === 'hook_and_two_taps' && task.started) {
    task.elapsedTicks = Math.min(task.totalTicks, task.elapsedTicks + 1);
    const sec = task.elapsedTicks / 60;
    if (sec < 15) task.segment = 'memorial';
    else if (sec < 26) task.segment = 'ledger';
    else if (sec < 40) task.segment = 'cup_hook';
    else if (sec < 57) task.segment = 'two_taps';
    else task.segment = 'empty_door';
    task.promptsVisible = sec < 57;
    if (task.elapsedTicks >= task.totalTicks && (task.taps >= 2 || task.waitForInez)) {
      task.ready = true;
    }
  }
  return task;
}

export function taskActions(task, ticks = 0) {
  if (!task || task.ready) return [];
  switch (task.id) {
    case 'press_wheel':
      return task.pressStopped
        ? [{ id: 'record_negative', label: 'Take persistent negative (listeners dispersed)' }]
        : [{ id: 'stop_rollers', label: 'Stop press rollers (noise 38 → 0)' }, { id: 'restart_rollers', label: 'Restart rollers (alt)' }];
    case 'exchange_mill':
    case 'exchange_switch':
    case 'exchange_ridge':
      return task.dropped
        ? [{ id: 'resume_call', label: `Resume dropped ${task.callSign} spool` }]
        : [{ id: 'patch_call', label: `Patch ${task.callSign} exchange` }, { id: 'simulate_drop', label: 'Simulate drop (test resume)' }];
    case 'ana_call':
      return [
        ...(!task.questionAsked ? [{ id: 'ask_tin', label: 'Ask about the sugar tin' }] : []),
        ...(task.dropped ? [{ id: 'resume_ana', label: 'Resume call from spool' }] : [{ id: 'hold_call', label: `Hold live call (${task.holdTicks}/${task.requiredTicks} ticks)` }]),
      ];
    case 'tag_crate':
      return [
        { id: 'dumbwaiter', label: 'Lower quietly via dumbwaiter' },
        { id: 'dining_room', label: 'Carry openly (confiscation receipt)' },
      ];
    case 'names_choice':
      return [
        ...(task.namesRead < 24 ? [{ id: 'read_batch', label: `Read next 8 names (${task.namesRead}/24)` }] : []),
        ...(task.namesRead >= 24 ? [{ id: 'publish', label: 'Publish names on memorial [E]' }, { id: 'seal', label: 'Seal envelopes for families [Q]' }] : []),
      ];
    case 'survey_mirror':
    case 'r05_rim':
      return task.aligned
        ? [{ id: 'confirm_beam', label: 'Lock aligned survey mirror beam' }]
        : [{ id: 'rotate_mirror', label: `Align mirror (${task.angleRad.toFixed(2)} / ${task.targetRad.toFixed(2)} rad)` }];
    case 'cradle_balance':
      return [{ id: 'fill_basket', label: `Load rock basket (${task.basketsFilled}/${task.required})` }];
    case 'pump_pulse1':
      return [{ id: 'fire_pulse', label: 'Fire water pulse 1 (channel)' }];
    case 'pump_pulse3':
      return [{ id: 'fire_pulse', label: `Fire pulse (${task.pump.pulses + 1}/3)` }];
    case 'extractor_fans': {
      const win = extractorFanWindow(ticks);
      return [{ id: 'cross_fans', label: win.safeToCross ? 'Cross between extractor fans (SAFE)' : 'Wait — fans loud / dust falling' }];
    }
    case 'gallery_grille':
      return [
        ...(!task.tokenMatched ? [{ id: 'match_token', label: 'Match split brass token halves' }] : []),
        ...(task.tokenMatched && task.dinnerCount < 24 ? [{ id: 'count_table', label: `Count dinner table (${task.dinnerCount}/24)` }] : []),
      ];
    case 'cable_station_seat':
      return [
        { id: 'place_toolbox', label: 'Set toolbox on empty chair' },
        { id: 'place_sandbag', label: 'Drop fixed sandbag on chair (alt)' },
      ];
    case 'splice_phrase':
      return task.matched
        ? [{ id: 'finish_compare', label: `Compare 6 s gap (${Math.round(task.compareTicks / 6) / 10}/6.0 s)` }]
        : [
          { id: 'order_strips', label: 'Order cut strips (date-1 → date-2 → date-3)' },
          { id: 'remote_booth', label: 'Use remote editing booth with captions (alt)' },
        ];
    case 'gauge_shadows':
      return [
        ...(!task.lowRead ? [{ id: 'read_low', label: 'Read lower flood gauge shadow' }] : []),
        ...(!task.highRead ? [{ id: 'read_high', label: 'Read upper awning flood gauge' }] : []),
      ];
    case 'infirmary_supplies':
      return [
        { id: 'carry_dry', label: 'Move cold boxes along upper dry walkway' },
        { id: 'use_dumbwaiter', label: 'Lift cold boxes by dumbwaiter (alt)' },
      ];
    case 'model_town':
      return [
        ...(!task.upright ? [{ id: 'turn_upright', label: 'Turn drowned model town upright' }] : []),
        ...(task.upright ? [{ id: 'trace_wire', label: 'Follow exposed independent dam cable' }] : []),
      ];
    case 'pressure_flags':
      return [{ id: 'count_flag', label: `Count pressure flag (${task.flagsCounted}/${task.required})` }];
    case 'slack_counterweight': {
      const cyc = counterweightCycle(ticks);
      return [{ id: 'cross_slack', label: cyc.safeToCross ? 'Cross beneath counterweight (SLACK)' : 'Wait — down stroke active' }];
    }
    case 'seal_bypass':
      return [
        { id: 'local_wheel', label: 'Turn noisy local wheel' },
        { id: 'remote_gate', label: `Close quiet remote gate (${task.gatesClosed}/2)` },
      ];
    case 'warehouse_lights':
      return [
        { id: 'cycle_row', label: `Alternate light row (${task.activeRow})` },
        { id: 'cut_chime', label: 'Sever Bell Carrier chime strap (alt)' },
      ];
    case 'furnace_islands':
      return [
        { id: 'advance_smoke', label: `Guide worker under smoke (${task.workersSafe}/${task.totalWorkers})` },
        { id: 'advance_conveyor', label: `Guide worker via cold conveyor (${task.workersSafe}/${task.totalWorkers})` },
      ];
    case 'casting_pit':
      return [
        { id: 'roll_coupling', label: `Roll coupling across pit (${task.advances}/2)` },
        { id: 'catch_rail', label: 'Recover coupling on catch rail (alt)' },
      ];
    case 'clear_steam_walls':
      return [
        ...(!task.steamShut ? [{ id: 'shut_steam', label: 'Shut steam valve' }] : []),
        ...(task.steamShut ? [{ id: 'move_walls', label: 'Move folding walls for dry table' }] : []),
      ];
    case 'hearing_testimony':
      return [
        ...(!task.testimonyHeard ? [{ id: 'hear_testimony', label: 'Take seat-17 & row-25 testimony' }] : []),
        ...(!task.lampChecked ? [{ id: 'check_lamp', label: 'Watch silent alarm lamp' }] : []),
        ...(task.testimonyHeard && task.lampChecked ? [{ id: 'street_hatch', label: 'Use delivery hatch (alt)' }] : []),
      ];
    case 'decoy_crossing':
      return [
        ...(task.scouts < 2 ? [{ id: 'scout', label: `Scout crossing (${task.scouts}/2)` }] : []),
        ...(task.scouts >= 2 ? [{ id: 'pull_decoy', label: 'Pull decoy cart clear' }] : []),
      ];
    case 'number_48_beds':
      return [{ id: 'mark_batch', label: `Number next 16 beds (${task.bedsMarked}/48)` }];
    case 'carry_volunteer':
      return task.dropped
        ? [{ id: 'pick_up', label: 'Regroup & lift volunteer again' }]
        : [{ id: 'carry_step', label: `Carry volunteer toward helipad (${task.progress}/${task.target})` }];
    case 'cut_three_snags':
      return [{ id: 'cut_snag', label: `Cut bypass snag (${task.snagsCut}/3)` }];
    case 'divert_heat_outlet':
      return [
        ...(!task.patrolDiverted ? [{ id: 'divert', label: 'Divert patrol around heat outlet' }] : []),
        ...(task.patrolDiverted ? [{ id: 'check_flaps', label: 'Check fresh-air flaps outside' }] : []),
      ];
    case 'three_horns_r09': {
      const targets = [0, 45, 90];
      const out = [];
      for (let idx = 0; idx < 3; idx++) {
        if (Math.abs(task.angles[idx] - targets[idx]) > 10) {
          out.push({ id: `aim_horn_${idx + 1}`, label: `Aim horn ${idx + 1} (${task.angles[idx]}° → ${targets[idx]}°)` });
        }
      }
      return out;
    }
    case 'parallel_walkways':
      return task.transfer.groups
        .filter((g) => !g.arrived)
        .map((g) => ({ id: `arrive_${g.id}`, label: `Route group ${g.id} of 8 (${g.route})` }));
    case 'count_twenty_four':
      return [{ id: 'count_group', label: `Count group of 8 into staging (${task.counted}/24)` }];
    case 'ballast_test_drums':
      return [
        ...(task.drumsLoaded < 2 ? [{ id: 'load_drum', label: `Load water drum (${task.drumsLoaded}/2)` }] : []),
        ...(task.carSlipping ? [{ id: 'catch_return', label: 'Catch slipping test car return!' }] : []),
        { id: 'spare_drum', label: 'Hang spare drum for shorter repeat (alt)' },
      ];
    case 'valve_hall_isolate':
      return [
        ...(!task.publicClosed ? [{ id: 'close_public', label: 'Isolate public white line' }] : []),
        ...(!task.serviceClosed ? [{ id: 'close_service', label: 'Isolate repainted service line' }] : []),
      ];
    case 'speaker_order_answers': {
      const next = task.order[task.heard.length];
      return next ? [{ id: 'play_next', label: `Play final answer: ${next} (${task.heard.length}/4)` }] : [];
    }
    case 'relay_master_loop':
      return [{ id: 'listen_breath', label: 'Listen for pause breath before “clear”' }];
    case 'interrupt_bowl_call':
      return [{ id: 'interrupt', label: task.pauseWindow ? 'Interrupt master at pause (NOW)' : 'Wait for pause breath' }];
    case 'disconnect_lev_voice':
      return [
        ...(!task.disconnected ? [{ id: 'disconnect', label: 'Disconnect Lev’s voice by hand' }] : []),
        ...(task.disconnected ? [{ id: 'ana_reply', label: 'Wait for Ana’s two taps' }, { id: 'semaphore', label: 'Use Mira’s semaphore panels (alt)' }] : []),
      ];
    case 'personal_errand': {
      const step = ERRAND_STEPS_BY_BRANCH[task.branch]?.[task.errandStep];
      if (!step) return [];
      if (step === 'load_2_return_hesitation' && !task.returnHesitationDone)
        return [{ id: 'hesitate_return', label: 'Release the return handle' }];
      const load = /^load_([123])_/.exec(step);
      const id = load ? 'dock_load_' + load[1] : step;
      const labels = {
        six_windows: 'Check the six coach windows', kettle_and_stamp: 'Set down the kettle and stamp the card',
        twenty_four_lamps: 'Call the shelter about the 24 lamps', accessible_bed_layout: 'Lay out three rows with clear exits',
        letter: 'Turn over the letter', winter_order: 'Read the winter order',
        boarding_order_24_24: 'Check both groups of 24', two_baggage_passes: 'Check the two baggage passes',
        lena: 'Meet Lena', kettle: 'Carry the kettle', steward: 'Meet the steward',
        names_25_48_ordered: 'Radio rows 25 through 48', register: 'Confirm the winter register',
        schoolroom_confession_dependent: 'Visit the schoolroom', witness_selected: 'Read the three marks to the witness',
        medicine_delivery: 'Deliver the medicine box', radio_count: 'Confirm the final radio count',
      };
      const list = [{ id, step, label: load ? 'Dock cable load ' + load[1] : labels[step] }];
      if (step === 'accessible_bed_layout' && !task.blockedDoor)
        list.push({ id: 'block_door', label: 'Try the bed row across the doorway' });
      return list;
    }
    case 'hook_and_two_taps': {
      const sec = Math.floor(task.elapsedTicks / 60);
      if (sec < 40) return [{ id: 'advance_cut', label: `Clinic ending ${sec}s / 60s (${task.segment})` }];
      if (sec < 57) {
        return [
          { id: 'tap_cup', label: `Tap cup hook (${task.taps}/2)` },
          { id: 'wait_inez', label: 'Wait for Inez behind shutter' },
        ];
      }
      return [];
    }
    default:
      return [];
  }
}

export function performTaskAction(task, actionId, ticks = 0) {
  if (!task) return { ok: false, reason: 'no_task' };
  task.started = true;
  switch (task.id) {
    case 'press_wheel':
      if (actionId === 'stop_rollers') {
        task.pressStopped = true;
        task.noise = pressRollerNoise(true);
      } else if (actionId === 'restart_rollers') {
        task.pressStopped = false;
        task.noise = pressRollerNoise(false);
        task.alt = true;
        task.ready = true;
      } else if (actionId === 'record_negative' && task.pressStopped) {
        task.negativeSaved = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'exchange_mill':
    case 'exchange_switch':
    case 'exchange_ridge':
      if (actionId === 'simulate_drop') task.dropped = true;
      else if (actionId === 'resume_call') task.dropped = false;
      else if (actionId === 'patch_call' && !task.dropped) {
        task.patched = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'ana_call':
      if (actionId === 'ask_tin') task.questionAsked = true;
      else if (actionId === 'resume_ana') task.dropped = false;
      else if (actionId === 'hold_call') task.holdTicks = Math.min(task.requiredTicks, task.holdTicks + 60);
      else return { ok: false };
      if (task.questionAsked && task.holdTicks >= task.requiredTicks) task.ready = true;
      break;
    case 'tag_crate':
      if (actionId === 'dumbwaiter') {
        task.route = 'dumbwaiter';
        task.ready = true;
      } else if (actionId === 'dining_room') {
        task.route = 'dining_room';
        task.receiptIssued = true;
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'names_choice':
      if (actionId === 'read_batch') task.namesRead = Math.min(24, task.namesRead + 8);
      else if (actionId === 'publish' && task.namesRead >= 24) {
        task.alt = false;
        task.ready = true;
      } else if (actionId === 'seal' && task.namesRead >= 24) {
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'survey_mirror':
    case 'r05_rim':
      if (actionId === 'rotate_mirror') {
        task.angleRad = Math.min(task.targetRad, task.angleRad + 0.26);
        task.aligned = mirrorAligned(task.angleRad, task.targetRad);
      } else if (actionId === 'confirm_beam' && task.aligned) {
        task.ready = true;
      } else return { ok: false };
      break;
    case 'cradle_balance':
      if (actionId !== 'fill_basket') return { ok: false };
      task.basketsFilled += 1;
      if (task.basketsFilled >= task.required) task.ready = true;
      break;
    case 'pump_pulse1':
    case 'pump_pulse3': {
      if (actionId !== 'fire_pulse') return { ok: false };
      const res = firePumpPulse(task.pump);
      if (task.id === 'pump_pulse1' && res.pulses >= 1) task.ready = true;
      if (task.id === 'pump_pulse3' && res.cleared) task.ready = true;
      break;
    }
    case 'extractor_fans':
      if (actionId !== 'cross_fans') return { ok: false };
      if (!extractorFanWindow(ticks).safeToCross) return { ok: false, reason: 'fans_loud' };
      task.crossedSafe = true;
      task.ready = true;
      break;
    case 'gallery_grille':
      if (actionId === 'match_token') task.tokenMatched = true;
      else if (actionId === 'count_table' && task.tokenMatched) {
        task.dinnerCount = Math.min(24, task.dinnerCount + 8);
        if (task.dinnerCount === 24) task.ready = true;
      } else return { ok: false };
      break;
    case 'cable_station_seat':
      if (actionId === 'place_toolbox' || actionId === 'place_sandbag') {
        task.weightPlaced = actionId === 'place_toolbox' ? 'toolbox' : 'sandbag';
        task.recorderExposed = true;
        task.alt = actionId === 'place_sandbag';
        task.ready = true;
      } else return { ok: false };
      break;
    case 'splice_phrase':
      if (actionId === 'order_strips' || actionId === 'remote_booth') {
        task.strips = ['date-1', 'date-2', 'date-3'];
        const res = spliceTapeOrder(task.strips);
        task.matched = res.matched;
        task.directive = res.directive;
        task.alt = actionId === 'remote_booth';
      } else if (actionId === 'finish_compare' && task.matched) {
        task.compareTicks = SIX_MISSING_SECONDS_TICKS;
        task.directive = PRE_CUT_DIRECTIVE;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'gauge_shadows':
      if (actionId === 'read_low') task.lowRead = true;
      else if (actionId === 'read_high') task.highRead = true;
      else return { ok: false };
      if (task.lowRead && task.highRead) task.ready = true;
      break;
    case 'infirmary_supplies': {
      const status = floodWalkwayStatus(task.surgeM);
      if (actionId === 'carry_dry' && !status.upperWalkwayDry) return { ok: false, reason: 'flooded' };
      task.usedDumbwaiter = actionId === 'use_dumbwaiter';
      task.alt = task.usedDumbwaiter;
      task.boxesMoved = 2;
      task.ready = true;
      break;
    }
    case 'model_town':
      if (actionId === 'turn_upright') task.upright = true;
      else if (actionId === 'trace_wire' && task.upright) {
        task.damCableExposed = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'pressure_flags':
      if (actionId !== 'count_flag') return { ok: false };
      task.flagsCounted += 1;
      if (task.flagsCounted >= task.required) task.ready = true;
      break;
    case 'slack_counterweight':
      if (actionId !== 'cross_slack') return { ok: false };
      if (!counterweightCycle(ticks).safeToCross) return { ok: false, reason: 'down_stroke' };
      task.crossedOnSlack = true;
      task.ready = true;
      break;
    case 'seal_bypass':
      if (actionId === 'local_wheel') {
        task.mode = 'local_wheel';
        task.alt = false;
        task.ready = true;
      } else if (actionId === 'remote_gate') {
        task.mode = 'remote_gates';
        task.gatesClosed += 1;
        task.alt = true;
        if (task.gatesClosed >= 2) task.ready = true;
      } else return { ok: false };
      break;
    case 'warehouse_lights':
      if (actionId === 'cycle_row') {
        task.activeRow = (task.activeRow + 1) % 3;
        const st = warehouseRowLight(task.activeRow, task.shadowRow, task.bellStrapCut);
        task.shadowExposed = st.shadowExposed;
        if (task.shadowExposed && task.activeRow === 1) task.ready = true;
      } else if (actionId === 'cut_chime') {
        task.bellStrapCut = true;
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'furnace_islands':
      if (actionId === 'advance_smoke' || actionId === 'advance_conveyor') {
        task.mode = actionId === 'advance_conveyor' ? 'conveyor' : 'smoke';
        task.alt = actionId === 'advance_conveyor';
        task.workersSafe += 1;
        if (task.workersSafe >= task.totalWorkers) task.ready = true;
      } else return { ok: false };
      break;
    case 'casting_pit':
      if (actionId === 'roll_coupling') {
        task.advances += 1;
        if (task.advances >= 2) task.ready = true;
      } else if (actionId === 'catch_rail') {
        task.recoveredCatchRail = true;
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'clear_steam_walls':
      if (actionId === 'shut_steam') task.steamShut = true;
      else if (actionId === 'move_walls' && task.steamShut) {
        task.wallsMoved = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'hearing_testimony':
      if (actionId === 'hear_testimony') {
        task.testimonyHeard = true;
        task.seatResolution = resolveSeatConflict('A', 'A');
      } else if (actionId === 'check_lamp') {
        task.lampChecked = true;
      } else if (actionId === 'street_hatch' && task.testimonyHeard && task.lampChecked) {
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      if (task.testimonyHeard && task.lampChecked && actionId !== 'street_hatch') task.ready = true;
      break;
    case 'decoy_crossing':
      if (actionId === 'scout') task.scouts += 1;
      else if (actionId === 'pull_decoy' && task.scouts >= 2) {
        task.decoyPulled = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'number_48_beds':
      if (actionId !== 'mark_batch') return { ok: false };
      task.bedsMarked = Math.min(48, task.bedsMarked + 16);
      if (task.bedsMarked >= 48) task.ready = true;
      break;
    case 'carry_volunteer':
      if (actionId === 'pick_up') task.dropped = false;
      else if (actionId === 'carry_step' && !task.dropped) {
        task.progress += 1;
        if (task.progress >= task.target) task.ready = true;
      } else return { ok: false };
      break;
    case 'cut_three_snags':
      if (actionId !== 'cut_snag') return { ok: false };
      task.snagsCut += 1;
      if (task.snagsCut >= 3) task.ready = true;
      break;
    case 'divert_heat_outlet':
      if (actionId === 'divert') task.patrolDiverted = true;
      else if (actionId === 'check_flaps' && task.patrolDiverted) {
        task.flapsChecked = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'three_horns_r09': {
      if (actionId === 'aim_horn_1') task.angles[0] = 0;
      else if (actionId === 'aim_horn_2') task.angles[1] = 45;
      else if (actionId === 'aim_horn_3') task.angles[2] = 90;
      else return { ok: false };
      const status = bowlHornStatus(task.angles);
      task.aligned = status.corridorCleared;
      if (task.aligned) task.ready = true;
      break;
    }
    case 'parallel_walkways':
      if (!actionId.startsWith('arrive_')) return { ok: false };
      arriveGroup(task.transfer, Number(actionId.slice(-1)));
      if (task.transfer.tokenPunched) task.ready = true;
      break;
    case 'count_twenty_four':
      if (actionId !== 'count_group') return { ok: false };
      task.counted = Math.min(24, task.counted + 8);
      if (task.counted === 24) {
        task.tokenPunched = true;
        task.ready = true;
      }
      break;
    case 'ballast_test_drums':
      if (actionId === 'load_drum') {
        task.drumsLoaded += 1;
        if (task.drumsLoaded >= 2) task.carSlipping = true;
      } else if (actionId === 'catch_return' && task.carSlipping) {
        task.carSlipping = false;
        task.returnCaught = true;
        task.ready = true;
      } else if (actionId === 'spare_drum') {
        task.spareDrum = true;
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'valve_hall_isolate':
      if (actionId === 'close_public') task.publicClosed = true;
      else if (actionId === 'close_service') task.serviceClosed = true;
      else return { ok: false };
      if (task.publicClosed && task.serviceClosed) task.ready = true;
      break;
    case 'speaker_order_answers':
      if (actionId !== 'play_next') return { ok: false };
      if (task.heard.length < task.order.length) task.heard.push(task.order[task.heard.length]);
      if (task.heard.length === task.order.length) task.ready = true;
      break;
    case 'relay_master_loop':
      if (actionId !== 'listen_breath') return { ok: false };
      task.breathHeard = true;
      task.ready = true;
      break;
    case 'interrupt_bowl_call':
      if (actionId !== 'interrupt') return { ok: false };
      if (!task.pauseWindow && (ticks % 180) >= 60) return { ok: false, reason: 'wait_pause' };
      task.interrupted = true;
      task.ready = true;
      break;
    case 'disconnect_lev_voice':
      if (actionId === 'disconnect') task.disconnected = true;
      else if (actionId === 'ana_reply' && task.disconnected) {
        task.anaReplied = true;
        task.ready = true;
      } else if (actionId === 'semaphore' && task.disconnected) {
        task.semaphoreUsed = true;
        task.alt = true;
        task.ready = true;
      } else return { ok: false };
      break;
    case 'personal_errand': {
      const action = taskActions(task).find(a => a.id === actionId);
      if (!action) return { ok: false };
      if (actionId === 'block_door') task.blockedDoor = true;
      if (actionId === 'hesitate_return') task.returnHesitationDone = true;
      if (actionId.startsWith('dock_load_')) {
        const loadId = Number(actionId.slice(-1));
        stepCableLoad(task.cable, loadId);
        if (loadId === 1) task.clinicPowerOff = true;
        if (loadId === 3) {
          task.anaLast = true;
          task.arrivalBellRung = true;
        }
      }
      if (action.step) task.errandStep++;
      task.ready = task.errandStep === ERRAND_STEPS_BY_BRANCH[task.branch].length;
      break;
    }
    case 'hook_and_two_taps':
      if (actionId === 'advance_cut') {
        task.elapsedTicks = Math.min(task.totalTicks, Math.max(task.elapsedTicks, 40 * 60));
        task.segment = 'two_taps';
      } else if (actionId === 'tap_cup') {
        task.taps += 1;
        task.alt = false;
        if (task.taps >= 2) {
          task.elapsedTicks = task.totalTicks;
          task.segment = 'empty_door';
          task.promptsVisible = false;
          task.ready = true;
        }
      } else if (actionId === 'wait_inez') {
        task.waitForInez = true;
        task.alt = true;
        task.elapsedTicks = task.totalTicks;
        task.segment = 'empty_door';
        task.promptsVisible = false;
        task.ready = true;
      } else return { ok: false };
      break;
    default:
      task.ready = true;
  }
  return { ok: true, task };
}
