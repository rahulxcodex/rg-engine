import { createTaskState, performTaskAction, taskActions } from '../p0-field-engine.js';
// Exercise queue construction for the conditions a static route scan cannot see.
import { acknowledgeHelpers, choirDialogue, closingDialogue, errandDialogue, fieldDialogue, quietPad, jobDialogue } from '../field-dialogue.js';
import { enqueue, follow, issue, orders } from '../people-p06.js';

export function dialogueEvents(jobs, stops) {
  const fight = {};
  for (let tick = 0; tick < 300; tick++) quietPad(fight, true);
  const stop = id => stops.find(q => q.id === id);
  for (const order of orders) issue(fight, order, 6);
  const escort = { cues: fight.cues, walkers: [], stuck: 60, injured: true };
  const blocked = () => follow(escort, 6, { x: 0, z: 0 }, null, { move() {} }, () => false);
  blocked();
  escort.injured = false;
  blocked();
  const board = stop('certificate_board_review');
  const responses = [
    ['LINE', 'Deni: I’ve heard the other side.', 'Bela has copper at H2. I can dig another line at B2.'],
    ['BRAKE', 'Bo: Held under load.', 'Try the trial slope at K1 or Yun’s poles at E2.'],
    ['WITNESS', 'Pavel: There’s a name under the test.', 'Yara at the ferry or my register in the baths.'],
  ];
  for (const col of [1, 2, 3]) {
    const rows = responses.map(row => ({ certificate: row[0], dialogue: row[col] ?? 'Rafi: That work went elsewhere. We’ll prepare the ridge.' }));
    fieldDialogue(fight, {}, board, false, null, { rows });
  }
  for (const job of jobs) {
    const [offer] = job.tasks;
    enqueue(fight, job.id, jobDialogue(job, offer, true, false), 'defer');
    enqueue(fight, job.id, jobDialogue(job, offer, false, false, 'Deferred'), 'resume');
    enqueue(fight, job.id, jobDialogue(job, job.tasks.at(-1), false, true), 'late');
    enqueue(fight, job.id, job.giver + ' · What do you need today?', 'return');
  }
  acknowledgeHelpers(fight, { side: Object.fromEntries(jobs.map(j => [Number(j.id.slice(1)), { LateTurnIn: 'A' }])) }, jobs);
  for (const branch of ['A', 'B']) {
    const choices = Object.fromEntries(['Chair','Voice','Names','Power','Tag','Crew','Steward'].map(k => [k, branch]));
    const state = { choices, side: { 8: 'Choice' + branch, 23: 'Choice' + branch, 24: 'Choice' + branch } };
    for (const id of ['convene_baths','hearing_testimony','coupled_boss','return_empty_stretcher',
      'elected_authority_meet','speaker_order_answers'])
      fieldDialogue(fight, state, stop(id), false, null, { second_bell_unlocked: branch === 'A' });
    choirDialogue(fight, state, {});
    choirDialogue(fight, { choices, side: {} }, {});
    for (const departure of ['THE_LIST','THE_SWAP','SECOND_BELL']) {
      const task = createTaskState('personal_errand', { departureBranch: departure });
      while (!task.ready) {
        const action = taskActions(task).at(-1);
        if (!performTaskAction(task, action.id).ok) throw Error(action.id);
        errandDialogue(fight, state, task, action.id);
      }
    }
    const hook = stop('hook_and_two_taps');
    for (const segment of ['memorial','ledger','cup_hook']) closingDialogue(fight, state, { id: hook.id, segment }, hook.line);
  }
  return fight.cues;
}
