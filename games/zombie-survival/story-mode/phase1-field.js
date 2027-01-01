import { waypoint } from './infected-p05.js';

// Keep the map, world marker and action prompt on the same saved branch.
const alternate = { ledger: 'freezer', fuse: 'crossing', key: 'power' };

export function targetFor(stops, jobs, opening, fight) {
  const index = fight.job;
  const task = jobs[index]?.tasks[opening.jobs[index]];
  if (task) return task;
  const q = stops[opening.step];
  return q?.other && opening.choices.includes(alternate[q.id]) ? { ...q, ...q.other } : q;
}

export function availableJobs(jobs, state) {
  return jobs.flatMap((job, i) =>
    (state.mission ?? 41) > (job.after ?? i + 1) && state.travel.opening.jobs[i] < job.tasks.length ? [i] : []);
}

export function escortReady(fight, pad) {
  return fight.escort && !fight.recovering &&
    Math.hypot(fight.escort.x - pad.x, fight.escort.z - pad.z) <= 2.5;
}

// One fixed step. Followers stop in cover when Lev gets too far ahead.
export function escortResidents(fight, player, start, world, solid) {
  const pair = fight.residents ??= [0,1].map(i => ({ x:start.x-i, z:start.z, kind:'Walker' }));
  for (const [i, person] of pair.entries()) {
    const target = i ? pair[0] : player;
    const d = Math.hypot(target.x-person.x, target.z-person.z);
    person.moving = false;
    if (d < 1.2 || d > 20) continue;
    const next = waypoint(person, target, solid, fight.ticks, i);
    const dx = next.x-person.x, dz = next.z-person.z;
    const scale = Math.min(1, 0.053/Math.max(0.001, Math.hypot(dx,dz)));
    if (dx || dz) {
      person.heading = Math.atan2(-dx, dz);
      world.move(person, dx*scale, dz*scale, solid);
      person.moving = true;
    }
  }
}

export function advanceCart(fight, player, start, end) {
  const x = fight.cartX ?? start.x;
  if (Math.abs(player.z-start.z) > 1.6 || player.x < x-1.8 || player.x > x+1.8) return;
  fight.cartX = Math.min(end.x, x+0.055, Math.max(x, player.x+0.8));
}
