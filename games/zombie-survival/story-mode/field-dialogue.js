// Conditional turns are selected when their field event succeeds. Persist the
// resulting captions in the normal queue so a reload never re-rolls a choice.
import { voices } from './recordings.js';
import { enqueue, enqueueHud } from './people-p06.js';

const lines = new Map(voices.map(([id, speaker, words]) => [id.slice(3), speaker + ' · ' + words]));
function say(fight, event, branch, ...ids) {
  for (const id of ids) {
    const text = lines.get(id);
    if (text) enqueue(fight, event, text, branch, 'vo_' + id);
  }
}

export function departureCode(value) {
  return ({ TheList: 'THE_LIST', TheSwap: 'THE_SWAP', SecondBell: 'SECOND_BELL' })[value] ?? value;
}

const supplied = outcome => outcome === 'ChoiceA' || outcome?.LateTurnIn === 'A';

export function fieldDialogue(fight, state, q, alt, text, board) {
  const choices = state.choices ?? {};
  const turn = (branch, ...ids) => say(fight, q.id, branch, ...ids);
  if (q.id === 'convene_baths') {
    turn(choices.Voice, choices.Voice === 'A' ? 'm30_entry_ana_1609_1' : 'm30_entry_saye_1609_2');
  }
  if (q.id === 'return_empty_stretcher') {
    turn(choices.Power, choices.Power === 'A' ? 'm33_inez_1700_1' : 'm33_nara_1700_2');
  }
  if (q.id === 'elected_authority_meet') {
    turn(choices.Chair, choices.Chair === 'A' ? 'm38_saye_1831_1' : 'm38_pavel_1831_2');
    if (choices.Names === 'B') turn('sealed', 'm38_family_1831_3');
  }
  if (q.id === 'hook_and_two_taps' || q.id === 'personal_errand') return;
  if (text) enqueue(fight, q.id, text, alt ? 'B' : 'A');
  const hud = alt ? q.altHud : q.hud;
  if (hud) enqueueHud(fight, q.id, hud, alt ? 'B' : 'A');
  if (q.id === 'hearing_testimony') turn(choices.Tag, 'm30_entry_pavel_1609_3');
  if (q.id === 'coupled_boss')
    turn(choices.Crew, choices.Crew === 'A' ? 'm32c_bo_1659_1' : 'm32c_bo_1659_2');
  if (q.id === 'certificate_board_review') {
    const seen = new Set();
    for (const row of board.rows) {
      const speaker = { LINE: 'Deni', BRAKE: 'Bo', WITNESS: 'Pavel' }[row.certificate];
      const line = row.dialogue.includes(': ') ? row.dialogue.replace(': ', ' · ') : speaker + ' · ' + row.dialogue;
      if (!seen.has(line)) enqueue(fight, q.id, line, row.certificate);
      seen.add(line);
    }
  }
  if (q.id === 'speaker_order_answers' && board.second_bell_unlocked) turn('cable', 'm38_inez_1831_4');
}

export function choirDialogue(fight, state, encounter) {
  if (encounter.interruptionPlayed) return;
  encounter.interruptionPlayed = true;
  const side = state.side ?? {};
  const turn = (branch, id) => say(fight, 'choir_boss', branch, id);
  if (supplied(side[23])) turn('observers', 'm39c_mira_1861_1');
  if (side[24] === 'ChoiceB' || side[24]?.LateTurnIn === 'B') return;
  if (supplied(side[24])) turn('warning', 's24_field_inez_1484');
  else turn('manual', 'm39c_lev_1861_2');
  turn(state.choices.Chair, state.choices.Chair === 'A' ? 'm39c_saye_1861_3' : 'm39c_saye_1861_4');
}

export function acknowledgeHelpers(fight, state, jobs) {
  const names = new Set();
  for (const job of jobs) {
    const side = Number(job.id.slice(1));
    if (state.side?.[side]?.LateTurnIn) names.add(job.giver.toLowerCase());
  }
  for (const name of names) say(fight, 'late_helper', name, 'm40_late_' + name + '_bo_193');
  if (names.size) say(fight, 'late_helper', 'thanks', 'm40_late_bo_193');
}

// Each action owns its own exchange. Never queue a departure by prefix.
export function errandDialogue(fight, state, task, action) {
  const { Chair, Voice, Steward } = state.choices;
  const turn = (...ids) => say(fight, task.id, task.branch, ...ids);
  if (!task.introduced) {
    task.introduced = true;
    turn('m40c_ana_1890');
  }
  switch (action) {
    case 'kettle_and_stamp': return turn('m40c_list_bo_1912_1', 'm40c_list_inez_1912_2', 'm40c_list_lev_1912_3');
    case 'twenty_four_lamps': return turn('m40c_list_ana_1913_1', 'm40c_list_tavi_1913_2');
    case 'block_door': return turn('m40c_list_inez_1914_1');
    case 'letter': return turn('m40c_list_ana_1915_1', 'm40c_list_lev_1915_2');
    case 'winter_order': return turn(Chair === 'A' ? 'm40c_list_saye_1915_3' : 'm40c_list_pavel_1915_4');
    case 'boarding_order_24_24': return turn('m40c_swap_bo_1919_1', 'm40c_swap_ana_1919_2', 'm40c_swap_lev_1919_3');
    case 'lena': return turn('m40c_swap_lena_1920_1', 'm40c_swap_lev_1920_2', 'm40c_swap_lena_1920_3');
    case 'steward': return turn(Steward === 'A' ? 'm40c_swap_nara_1921_1' : 'm40c_swap_inez_1921_2');
    case 'names_25_48_ordered': return turn('m40c_swap_ana_97', 'm40c_swap_ana_98');
    case 'register': return turn('m40c_swap_authority_1921_3', 'm40c_swap_ana_1921_4', 'm40c_swap_authority_1921_5');
    case 'schoolroom_confession_dependent': return Voice === 'A'
      ? turn('m40c_swap_learner_1922_1', 'm40c_swap_lev_1922_2') : turn('m40c_swap_learner_1922_3');
    case 'witness_selected': return turn('m40c_cable_rafi_1926_1', 'm40c_cable_lev_1926_2',
      supplied(state.side?.[8]) ? 'm40c_cable_yara_1926_3' : 'm40c_cable_pavel_1926');
    case 'dock_load_1': return turn('m40c_cable_rafi_1927_1', 'm40c_cable_lev_1927_2', 'm40c_cable_alma_1927_3');
    case 'hesitate_return': return turn('m40c_cable_deni_1928_1');
    case 'dock_load_2': return turn('m40c_cable_ivo_1928_2', 'm40c_cable_lev_1928_3', 'm40c_cable_ivo_1928_4');
    case 'dock_load_3': return turn('m40c_cable_ana_1929_1', 'm40c_cable_lev_1929_2',
      'm40c_cable_ana_1929_3', 'm40c_cable_rafi_1929_4');
    case 'medicine_delivery': return turn('m40c_cable_inez_1930_1', 'm40c_cable_inez_1930_2');
    case 'radio_count': return turn('m40c_cable_bo_1930_3', 'm40c_cable_ana_1930_4', 'm40c_cable_lev_1930_5');
  }
}

export function closingDialogue(fight, state, task, text) {
  if (task.lastSpokenSegment === task.segment) return;
  task.lastSpokenSegment = task.segment;
  const { Voice, Chair } = state.choices;
  if (task.segment === 'memorial') {
    if (Voice === 'A') say(fight, task.id, Voice, 'm22d_lev_1268_2');
    else say(fight, task.id, Voice, 'm22c_supervisor_1260', 'm40d_ana_1938_1');
  } else if (task.segment === 'ledger') {
    if (Chair === 'A') say(fight, task.id, Chair, 'm40d_saye_1939_1');
    else say(fight, task.id, Chair, 'm40d_pavel_1939_2', 'm40d_saye_1939_3');
  } else if (task.segment === 'cup_hook') enqueue(fight, task.id, text);
}

// Campaign L142 — Talk rules for any valley contact, including Saye's recorded
// defer ("I’ll keep it here.") and completed return ("What do you need today?").
export function contactDialogue(fight, giver, event, branch = 'return') {
  const key = String(giver ?? '').trim().toLowerCase();
  if (branch === 'defer') {
    say(fight, event, 'defer', 'common_lev_142_0', 'contact_' + key + '_1421');
    return;
  }
  const id = 'vo_contact_' + key + '_1423';
  if (lines.has(id.slice(3))) enqueue(fight, event, lines.get(id.slice(3)), 'return', id);
  else enqueue(fight, event, giver + ' · What do you need today?', 'return');
}

// Campaign L144 — Private goods & restitution. Never blocks a required witness.
export function propertyDialogue(fight, state, action, opts = {}) {
  const event = opts.event ?? 'private_goods';
  const ledger = (state.property ??= { owed: 0, outside: false, witnessBlocked: false });
  if (action === 'take') {
    ledger.owed += 1;
    ledger.outside = false;
    ledger.witnessBlocked = false;
    say(fight, event, 'take', 'property_resident_144_0');
    return ledger;
  }
  if (action === 'return') {
    ledger.owed = Math.max(0, ledger.owed - 1);
    ledger.outside = false;
    ledger.witnessBlocked = false;
    say(fight, event, 'return', 'common_lev_144_1', 'property_resident_144_3');
    return ledger;
  }
  if (action === 'account') {
    const settled = Boolean(opts.repaid) || ledger.owed === 0;
    if (settled) ledger.owed = 0;
    ledger.outside = !settled;
    ledger.witnessBlocked = false;
    say(fight, event, settled ? 'settled' : 'unsettled',
      'common_lev_144_2',
      settled ? 'property_resident_144_3' : 'property_resident_144_4');
    return ledger;
  }
  return ledger;
}

export function jobDialogue(job, task, alt, late, outcome) {
  if (task.offer) {
    if (alt) return 'Lev · Mark it for me. I’ll come back.\n' + job.giver + ' · I’ll keep it here.';
    if (outcome === 'Deferred') return 'Lev · Where were we?';
  }
  const line = alt ? task.altLine : task.line;
  if (!task.end || !late) return line;
  return [line, job.giver + ' · It came too late for the first run. Take this for the crossing.'].filter(Boolean).join('\n');
}

// I2, Sector 07 pad. Count simulation ticks only while stationary and safe.
export function quietPad(fight, quiet) {
  if (fight.dispatcherHeard) return;
  if (!quiet) {
    delete fight.quietTicks;
    return;
  }
  fight.quietTicks = (fight.quietTicks ?? 0) + 1;
  if (fight.quietTicks === 300) {
    fight.dispatcherHeard = true;
    enqueue(fight, 'I2', 'Dispatcher · Too early.');
  }
}
