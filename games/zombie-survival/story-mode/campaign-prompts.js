import { availablePhaseJobs } from './phase4-5-field.js';
import { availablePhase67Jobs } from './phase6-7-field.js';
import { availableJobs } from './phase1-field.js';
import { voices } from './recordings.js';

// Keep the owner phase with the task. Several jobs open on the last beat
// of their phase, and the same array index means different jobs in each.
export function jobOptions(state, early, later) {
  if (!state.mission || state.mission > 38 || state.departure_committed) return [];
  const options = availableJobs(early, state).map(index => ({ phase: 1, index }));
  later.forEach((jobs, offset) => {
    const phase = offset + 4;
    const available = phase <= 5 ? availablePhaseJobs : availablePhase67Jobs;
    for (const index of available(jobs, state, 'phase' + phase)) options.push({ phase, index });
  });
  return options;
}

export function certificateSummary(board) {
  return board.rows.map(row => {
    const sources = ['a', 'b'].filter(k => !row['source_' + k + '_spent'])
      .map(k => row['source_' + k] + ' at ' + row['location_' + k]);
    return row.certificate + ' · ' + (row.present ? 'held' : sources.join(' or ') || 'both spent');
  }).join(' | ');
}

export function musterSummary(plan) {
  const lines = [
    certificateSummary(plan.certificates),
    'Missed fragments · ' + (plan.missed_fragments.join(', ') || 'none'),
    'Open jobs · ' + (plan.unresolved_jobs.join(', ') || 'none'),
  ];
  if (plan.late_turn_ins?.length) lines.push('Late turn-ins · ' + plan.late_turn_ins.join(', '));
  if (plan.chair_state) lines.push('Chair · ' + plan.chair_state + (plan.names_state ? ' · Names · ' + plan.names_state : ''));
  if (plan.all_three_desk_lamp_off) lines.push('Inez clicks off the desk lamp');
  lines.push('Departures · ' + plan.available_departures.join(' / '));
  if (plan.prompt) lines.push(plan.prompt);
  return lines.join('\n');
}

export function scriptLines(prefix) {
  return voices.filter(([id]) => id.startsWith(prefix))
    .sort(([a], [b]) => a.localeCompare(b, 'en', { numeric: true }))
    .map(([, speaker, text]) => speaker + ' · ' + text).join('\n');
}

const districtBeds = {
  A: 'amb_chalk_crown_mine', E: 'amb_chalk_crown_mine',
  B: 'amb_pine_radio_studio', C: 'amb_reed_port_lake', L: 'amb_reed_port_lake',
  D: 'amb_dam_crest', F: 'amb_civic_steps',
  G: 'amb_east_works_crosswire', H: 'amb_east_works_crosswire',
  I: 'amb_west_road_clinic', J: 'amb_ration_rail_yard', K: 'amb_ration_rail_yard',
};
export function districtBed(site, distance) {
  return distance < 120 ? districtBeds[site.id[0]] ?? 'wind' : 'wind';
}
