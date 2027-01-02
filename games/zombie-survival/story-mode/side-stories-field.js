// Deterministic 60 Hz sustained field-task engine & downstream state specs
// for all 24 Second Bell side stories (S01-S24).
// Enforces physical multi-step interactions so no side-story field scene
// can be bypassed with a single press in valley.js.

export const SIDE_STORY_SPECS = {
  S01: {
    id: 'S01', num: 1, title: 'The last jar', giver: 'Inez', faction: 'Clinic',
    opensAfter: 1, targetMission: 33, certOnA: null,
    steps: {
      'S01-0': ['follow_condensation'],
      'S01-1': ['lift_tray_left', 'steady_frost'],
      'S01-2': ['lift_tray_right', 'balance_trays'],
      'S01-3': ['take_blue_jar', 'step_past_sleepers'],
      'S01-4': ['present_jar'],
    },
    choiceA: 'Give it to Inez. A patient can walk the drill route.',
    choiceB: 'Treat the volunteer. They pull the stretcher up the steps for Lev.',
    fallback: 'Carry the volunteer the long way.',
  },
  S02: {
    id: 'S02', num: 2, title: 'No fixed address', giver: 'Deni', faction: 'Clinic',
    opensAfter: 2, targetMission: 33, certOnA: null,
    steps: {
      'S02-0': ['inspect_visor_photo'],
      'S02-1': ['match_checked_sleeve'],
      'S02-2': ['trace_alarm_loft', 'unpin_key'],
      'S02-3': ['place_key'],
    },
    choiceA: 'Leave the key. Deni opens a roof crossing.',
    choiceB: 'Hand it to the tenants. They clear the garden for the stretcher.',
    fallback: 'Use the exposed road.',
  },
  S03: {
    id: 'S03', num: 3, title: 'Cold supper', giver: 'Nara', faction: 'Rail',
    opensAfter: 3, targetMission: 31, certOnA: null,
    steps: {
      'S03-0': ['feel_cold_draft'],
      'S03-1': ['latch_shutter_1'],
      'S03-2': ['latch_shutter_2'],
      'S03-3': ['latch_shutter_3', 'check_date_wheel'],
      'S03-4': ['distribute_tins'],
    },
    choiceA: 'Share out early. Residents clear the shopping arcade.',
    choiceB: 'Reserve tins for escorts. Two porters move the cart while Lev scouts.',
    fallback: 'Move the cart yourself.',
  },
  S04: {
    id: 'S04', num: 4, title: 'The rain register', giver: 'Pavel', faction: 'Rail',
    opensAfter: 4, targetMission: 15, certOnA: null,
    steps: {
      'S04-0': ['trace_blue_ink'],
      'S04-1': ['lift_wet_census'],
      'S04-2': ['hang_on_slats', 'air_bakery_vent'],
      'S04-3': ['deliver_census'],
    },
    choiceA: 'Post it. Residents recognize the shelter list and open the front entrance.',
    choiceB: 'Return it. Pavel gives the laundry key and vouches privately.',
    fallback: 'Search the alley or face the gate interview.',
  },
  S05: {
    id: 'S05', num: 5, title: 'A brakeman’s thumb', giver: 'Bo', faction: 'Rail',
    opensAfter: 6, targetMission: 32, certOnA: 'BRAKE',
    steps: {
      'S05-0': ['inspect_stop_lines'],
      'S05-1': ['measure_five_fingers'],
      'S05-2': ['release_trolley', 'verify_pointer_mark'],
      'S05-3': ['fit_governor'],
    },
    choiceA: 'Fit it to the cable cradle. Earn BRAKE.',
    choiceB: 'Fit it to the test train. Start the return leg with one car sealed.',
    fallback: 'Close both cars manually.',
  },
  S06: {
    id: 'S06', num: 6, title: 'Green flags', giver: 'Mira', faction: 'Rail',
    opensAfter: 7, targetMission: 32, certOnA: null,
    steps: {
      'S06-0': ['locate_luggage_case'],
      'S06-1': ['lift_white_shoe', 'unfold_flags'],
      'S06-2': ['correct_volunteer_1'],
      'S06-3': ['correct_volunteer_2'],
      'S06-4': ['correct_volunteer_3'],
      'S06-5': ['issue_flags'],
    },
    choiceA: 'Issue high flags. They stay visible through steam on the trial run.',
    choiceB: 'Issue low flags. Volunteers reveal the undercarriage ambush early.',
    fallback: 'Use Bo’s audible warning.',
  },
  S07: {
    id: 'S07', num: 7, title: 'The borrowed net', giver: 'Ota', faction: 'Dock',
    opensAfter: 9, targetMission: 12, certOnA: null,
    steps: {
      'S07-0': ['listen_brass_weights'],
      'S07-1': ['dive_between_rings'],
      'S07-2': ['lift_low_note', 'haul_past_scale'],
      'S07-3': ['rig_eel_net'],
    },
    choiceA: 'Rig it as a pontoon barrier. Block one wader lane.',
    choiceB: 'Cut it into rescue lines. Get a free recovery on a missed crossing.',
    fallback: 'Leave both approaches open.',
  },
  S08: {
    id: 'S08', num: 8, title: 'A name in wax', giver: 'Yara', faction: 'Dock',
    opensAfter: 10, targetMission: 36, certOnA: 'WITNESS', boss: 'B10',
    steps: {
      'S08-0': ['trace_wax_packet'],
      'S08-1': ['follow_mast_shadow'],
      'S08-2': ['observe_red_sleeve'],
      'S08-3': ['slip_blank_docket'],
      'S08-4': ['roll_trolley_under_mast'],
      'S08-5': ['recover_wax_seal'],
      'S08-6': ['tie_brass_chain', 'stamp_witness_chain'],
    },
    choiceA: 'Ask Yara to countersign the rescue. Earn WITNESS.',
    choiceB: 'Pledge dock autonomy. Ferry workers guide one group under cover.',
    fallback: 'Guide all three groups.',
  },
  S09: {
    id: 'S09', num: 9, title: 'Copper saints', giver: 'Bela', faction: 'Rail',
    opensAfter: 13, targetMission: 28, certOnA: 'LINE',
    steps: {
      'S09-0': ['sort_tag_cutouts'],
      'S09-1': ['reach_dark_coil', 'lift_limewood_saint'],
      'S09-2': ['hang_saint'],
    },
    choiceA: 'Rebuild the cable return. Earn LINE.',
    choiceB: 'Restore the casting crane. It carries the coupling across the pit.',
    fallback: 'Push the coupling by hand.',
  },
  S10: {
    id: 'S10', num: 10, title: 'Night wages', giver: 'Vik', faction: 'Rail',
    opensAfter: 13, targetMission: 27, certOnA: null,
    steps: {
      'S10-0': ['track_truck_tins'],
      'S10-1': ['count_twelve_packets', 'pass_tin_lid'],
      'S10-2': ['settle_wages'],
    },
    choiceA: 'Return wages. The missing team leaves a lit path home.',
    choiceB: 'Buy thermal coats. Workers take the cold conveyor without a pause.',
    fallback: 'Cross the islands with a restless group.',
  },
  S11: {
    id: 'S11', num: 11, title: 'The wrong number', giver: 'Min', faction: 'Rail',
    opensAfter: 14, targetMission: 29, certOnA: null,
    steps: {
      'S11-0': ['check_bell_cups_1_3', 'isolate_dead_cup_5'],
      'S11-1': ['hang_green_shade', 'deliver_message'],
      'S11-2': ['set_party_line'],
    },
    choiceA: 'Open a party line. The family invites Lev in.',
    choiceB: 'Keep it private. A neighbor leaves the balcony latch open.',
    fallback: 'Cross two occupied landings.',
  },
  S12: {
    id: 'S12', num: 12, title: 'A wall between us', giver: 'Eda', faction: 'Rail',
    opensAfter: 14, targetMission: 30, certOnA: null,
    steps: {
      'S12-0': ['thread_paired_envelopes'],
      'S12-1': ['route_curtain_hooks', 'face_chairs'],
      'S12-2': ['mediate_tenants'],
    },
    choiceA: 'Reunite them. A witness reads the duplicate tag at the hearing.',
    choiceB: 'Split the loft. Both send written statements, shortening the interrogation.',
    fallback: 'Lev must demonstrate the mismatch.',
  },
  S13: {
    id: 'S13', num: 13, title: 'All rise', giver: 'Sal', faction: 'Rail',
    opensAfter: 15, targetMission: 16, certOnA: null,
    steps: {
      'S13-0': ['match_charcoal_ticket'],
      'S13-1': ['lift_hearing_aid_carefully', 'check_collar_fold'],
      'S13-2': ['assign_clerk_post'],
    },
    choiceA: 'Seat her at the loop control. She kills one feedback surge.',
    choiceB: 'Escort her to the aisle. She ushers people through a side exit.',
    fallback: 'Operate the loop and stalls alone.',
  },
  S14: {
    id: 'S14', num: 14, title: 'Stamp duty', giver: 'Pavel', faction: 'Rail',
    opensAfter: 16, targetMission: 30, certOnA: 'WITNESS',
    steps: {
      'S14-0': ['wash_false_border'],
      'S14-1': ['align_chipped_stone_tile', 'separate_duplicate'],
      'S14-2': ['file_declaration'],
    },
    choiceA: 'File a sworn declaration. Earn WITNESS.',
    choiceB: 'Give the seal to the families. They challenge Saye’s statement directly.',
    fallback: 'The clerk accepts only Lev’s testimony.',
  },
  S15: {
    id: 'S15', num: 15, title: 'The white dog', giver: 'Kim', faction: 'Ridge',
    opensAfter: 17, targetMission: 20, certOnA: null, boss: 'B09',
    steps: {
      'S15-0': ['compare_pawprint_trails'],
      'S15-1': ['detach_rescue_harness', 'let_dog_nose_harness'],
      'S15-2': ['assign_harness'],
    },
    choiceA: 'Rig it on the lift. Catch a missed swing during the Rigger fight.',
    choiceB: 'Return it to the quarry team. They lock an extra platform in place.',
    fallback: 'Use the lower net.',
  },
  S16: {
    id: 'S16', num: 16, title: 'Measure twice', giver: 'Yun', faction: 'Ridge',
    opensAfter: 18, targetMission: 34, certOnA: 'BRAKE',
    steps: {
      'S16-0': ['set_sliding_vernier', 'compare_range_poles'],
      'S16-1': ['load_ballast', 'mark_witness_flex'],
      'S16-2': ['assign_governor'],
    },
    choiceA: 'Rebuild the cable governor. Earn BRAKE.',
    choiceB: 'Leave it on the quarry lift. Move all winter crates in one ride.',
    fallback: 'Carry the last crates up the switchback.',
  },
  S17: {
    id: 'S17', num: 17, title: 'Twelve left boots', giver: 'Ana', faction: 'Ridge',
    opensAfter: 20, targetMission: 36, certOnA: null,
    steps: {
      'S17-0': ['match_lamp_numbers'],
      'S17-1': ['pair_stitch_color', 'set_dry_walking_set'],
      'S17-2': ['assign_boots'],
    },
    choiceA: 'Fit the scouts. They find a shorter high route.',
    choiceB: 'Fit the injured. The rear group can walk without a stretcher.',
    fallback: 'Use the ordinary formation.',
  },
  S18: {
    id: 'S18', num: 18, title: 'A room of their own', giver: 'Tavi', faction: 'Ridge',
    opensAfter: 20, targetMission: 34, certOnA: null,
    steps: {
      'S18-0': ['clear_nesting_sleepers'],
      'S18-1': ['pin_salvage_flags_1', 'pin_salvage_flags_2'],
      'S18-2': ['tie_steward_key'],
    },
    choiceA: 'Give it to the clinic. Set up the winter infirmary immediately.',
    choiceB: 'Keep it communal. A volunteer crew tends the intake flaps.',
    fallback: 'Do both repairs.',
  },
  S19: {
    id: 'S19', num: 19, title: 'Weather permitting', giver: 'Deni', faction: 'Ridge',
    opensAfter: 21, targetMission: 35, certOnA: 'LINE',
    steps: {
      'S19-0': ['read_storm_pennants'],
      'S19-1': ['clear_snow_caps_1_3', 'engage_ski_tow'],
      'S19-2': ['assign_conductor'],
    },
    choiceA: 'String the cable circuit. Earn LINE.',
    choiceB: 'Light the lookout. The true signal stays visible through fog.',
    fallback: 'Listen or follow the gap indicators.',
  },
  S20: {
    id: 'S20', num: 20, title: 'A minute of silence', giver: 'Sal', faction: 'Ridge',
    opensAfter: 22, targetMission: 35, certOnA: null,
    steps: {
      'S20-0': ['pin_minute_strip'],
      'S20-1': ['record_forest_minute', 'match_bird_waveforms'],
      'S20-2': ['file_waveform_cards'],
    },
    choiceA: 'Play the difference. One imitation horn is identified on entry.',
    choiceB: 'Keep the silence. Hunters walk Lev around the false fork.',
    fallback: 'Test both sources.',
  },
  S21: {
    id: 'S21', num: 21, title: 'Vacancy', giver: 'Eda', faction: 'Dock',
    opensAfter: 23, targetMission: 36, certOnA: null,
    steps: {
      'S21-0': ['read_door_tags'],
      'S21-1': ['unhook_ribbon_book', 'hinge_lining_map'],
      'S21-2': ['assign_annex'],
    },
    choiceA: 'Reopen the staff passage. Move one team through a dry corridor.',
    choiceB: 'Leave the annex closed. Recover luminous sheets to mark every turn.',
    fallback: 'Use the winding kitchen route.',
  },
  S22: {
    id: 'S22', num: 22, title: 'No ballast', giver: 'Rafi', faction: 'Dock',
    opensAfter: 24, targetMission: 37, certOnA: null,
    steps: {
      'S22-0': ['inspect_eight_mark_scale'],
      'S22-1': ['balance_cases_mark_1_4', 'balance_cases_mark_5_8'],
      'S22-2': ['rig_ballast_solution'],
    },
    choiceA: 'Use weighted cases. The test car stays steady on its first ascent.',
    choiceB: 'Put rollers under the drums. Winch the test load back without a climb.',
    fallback: 'Handle the slipping car.',
  },
  S23: {
    id: 'S23', num: 23, title: 'The red stripe', giver: 'Mira', faction: 'Ridge',
    opensAfter: 25, targetMission: 39, certOnA: null,
    steps: {
      'S23-0': ['follow_red_stripe'],
      'S23-1': ['wipe_pane_1', 'wipe_pane_2', 'wipe_pane_3'],
      'S23-2': ['signal_spillway'],
    },
    choiceA: 'Station observers. They call the Choir’s next approach.',
    choiceB: 'Leave a reflective trail. It marks a dry retreat between pulses.',
    fallback: 'Read the gantry lights.',
  },
  S24: {
    id: 'S24', num: 24, title: 'The spare voice', giver: 'Inez', faction: 'Clinic',
    opensAfter: 26, targetMission: 39, certOnA: null,
    steps: {
      'S24-0': ['inspect_scratched_cylinder'],
      'S24-1': ['fit_crank_grip', 'open_horn_shutter'],
      'S24-2': ['record_warning_or_blank'],
    },
    choiceA: 'Use the warning. A frightened team waits outside the bell lane.',
    choiceB: 'Record blank air. Saye cannot interrupt the final override.',
    fallback: 'Move the team and interrupt Saye manually.',
  },
};

const ALL_SIDE_TASKS = new Map();
for (const spec of Object.values(SIDE_STORY_SPECS)) {
  for (const [taskId, steps] of Object.entries(spec.steps)) {
    ALL_SIDE_TASKS.set(taskId, { spec, taskId, steps });
  }
}

export function isSideStoryTask(taskId) {
  return ALL_SIDE_TASKS.has(taskId);
}

export function getSideStorySpec(sideCode) {
  return SIDE_STORY_SPECS[sideCode] ?? null;
}

export function createSideTaskState(taskId, options = {}) {
  const entry = ALL_SIDE_TASKS.get(taskId);
  if (!entry) return null;
  const { spec, steps } = entry;
  const isEnd = Object.keys(spec.steps).at(-1) === taskId;
  return {
    taskId,
    sideId: spec.id,
    steps,
    stepIndex: 0,
    ticks: 0,
    interrupted: false,
    ready: false,
    isEnd,
    isOffer: taskId.endsWith('-0'),
    choice: null,
    deferred: Boolean(options.deferred),
    completedSteps: [],
  };
}

export function tickSideTask(state, deltaTicks = 1) {
  if (!state) return state;
  state.ticks += Math.max(0, deltaTicks);
  return state;
}

export function interruptSideTask(state) {
  if (!state || state.ready) return state;
  state.interrupted = true;
  return state;
}

export function recoverSideTask(state) {
  if (!state) return state;
  state.interrupted = false;
  return state;
}

export function formatStepLabel(stepKey) {
  return stepKey
    .replaceAll('_', ' ')
    .replace(/^./, (c) => c.toUpperCase());
}

/**
 * Advances a multi-step side-story physical task deterministically.
 * Requires every authored step before setting `ready = true` so a single press
 * can never bypass a multi-step scene.
 */
export function stepSideTask(state, alt = false) {
  if (!state) return { ok: false, ready: false, alt: false, message: 'No active side task' };
  if (state.interrupted) {
    state.interrupted = false;
    return {
      ok: true,
      ready: false,
      alt: false,
      recovered: true,
      message: `Recovered at ${formatStepLabel(state.steps[state.stepIndex])}`,
    };
  }
  if (state.isOffer && alt) {
    state.deferred = true;
    state.ready = true;
    state.choice = 'defer';
    return { ok: true, ready: true, alt: true, deferred: true, message: `${state.sideId} deferred` };
  }
  if (state.stepIndex < state.steps.length) {
    const key = state.steps[state.stepIndex];
    state.completedSteps.push(key);
    state.stepIndex += 1;
    if (state.stepIndex >= state.steps.length) {
      state.ready = true;
      state.choice = state.isEnd ? (alt ? 'B' : 'A') : 'done';
      return {
        ok: true,
        ready: true,
        alt: Boolean(alt && state.isEnd),
        stepKey: key,
        message: `${formatStepLabel(key)} — ready`,
      };
    }
    return {
      ok: true,
      ready: false,
      alt: false,
      stepKey: key,
      remaining: state.steps.length - state.stepIndex,
      message: `${formatStepLabel(key)} (${state.stepIndex}/${state.steps.length})`,
    };
  }
  return { ok: true, ready: true, alt: Boolean(alt && state.isEnd), message: 'Already ready' };
}

/**
 * Returns deterministic animation & visibility directives for `side-stories-staging.js`
 * ensuring only the chosen A or B visual close appears.
 */
export function resolveSideStoryPropState(sideCode, outcome = 'Unstarted', progress = 0, timeSec = 0) {
  const isA = outcome === 'ChoiceA' || outcome === 'LateTurnInA';
  const isB = outcome === 'ChoiceB' || outcome === 'LateTurnInB';
  const resolved = isA || isB;
  return {
    sideCode,
    outcome,
    progress,
    showBranchA: isA,
    showBranchB: isB,
    showNeutral: !resolved,
    frostScale: sideCode === 'S01' ? Math.max(0.15, 1.0 - progress * 0.25) : 1.0,
    keySpinAngle: sideCode === 'S02' ? (isA ? timeSec * 1.4 : 0) : 0,
    shutterPulse: sideCode === 'S03' ? Math.sin(timeSec * 5.0) * 0.015 * (resolved ? 0 : 1) : 0,
    sheetTranslucent: sideCode === 'S04' && progress >= 2,
    bellCup5Tilt: sideCode === 'S11' ? 0.35 + Math.sin(timeSec * 2.2) * 0.14 : 0,
    curtainOpen: sideCode === 'S12' && isA,
    snowRevealRatio: sideCode === 'S19' ? Math.min(1, progress / 3) : 0,
    panesCleaned: sideCode === 'S23' ? Math.min(3, progress) : 0,
    cylinderSpin: sideCode === 'S24' && (progress >= 2 || resolved) ? timeSec * 2.5 : 0,
  };
}
