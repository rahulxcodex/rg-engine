// Encounter state lives with the 60 Hz field snapshot. No audio or wall clock gates.
import { spawn } from './infected-p05.js';

const tells = {
  lantern: [96, 'Lantern ↑ · leave the stripe', 'Charge missed · plate exposed'],
  stamp: [84, 'Red sleeve ↑ · clear the tray', 'Stamp down · place the docket'],
  sweep: [78, 'Bubbles ↑ · step off the plank', 'Sweep missed · pull the handle'],
};

export function fieldHint(q, fight) {
  const a = fight.arena;
  if (q.damage) {
    const hits = a?.id === q.id ? a.damage : 0;
    return q.boss + ' · F · ' + (q.boss === 'B02' ? (hits < 90 ? 'Left knot' : 'Right knot') : 'Weak point') +
      ' · ' + hits + '/' + q.damage + ' · or use E';
  }
  if (tells[q.timing]) {
    if (a?.id !== q.id) return 'Approach the mark';
    if (a.ready) return tells[q.timing][2];
    return tells[q.timing][1] + ' · ' + Math.ceil(a.left/6)/10 + ' s' +
      (a.misses >= 2 ? ' · ● → ○ Move 2 m away, then return' : '') +
      (a.misses >= 3 ? ' · Q slower tell' : '');
  }
  if (q.timing === 'pipe') {
    const t = fight.ticks % 150;
    return (t < 30 ? '▰  ▱' : t >= 60 && t < 90 ? '▱  ▰' : '▱  ▱') +
      (fight.firstTap ? ' · E on second beat' : ' · E on first beat');
  }
  if (q.timing === 'dial') return fight.ticks % 150 < 55 ? 'Fish on yellow · E' : 'Wait for yellow';
  if (q.timing === 'points') return fight.ticks % 180 < 90 ? 'White · E' : 'Red · wagon approaching';
  return '';
}

export function checkAction(q, alt, fight) {
  if (alt && q.damage && !(fight.arena?.id === q.id && fight.arena.damage >= q.damage))
    return fieldHint(q,fight);
  if (alt) return '';
  if (tells[q.timing] && !(fight.arena?.id === q.id && fight.arena.ready)) return fieldHint(q,fight);
  if (q.timing === 'pipe') {
    const t = fight.ticks % 150;
    if (t >= 60 && t < 90 && fight.firstTap && fight.ticks - fight.firstTap < 90) {
      delete fight.firstTap;
      return '';
    }
    if (t < 30) fight.firstTap = fight.ticks;
    return fieldHint(q,fight);
  }
  if ((q.timing === 'points' && fight.ticks % 180 >= 90) ||
      (q.timing === 'dial' && fight.ticks % 150 >= 55)) return fieldHint(q,fight);
  return '';
}

export function arenaStep(q, fight, distance, side) {
  if (!q?.boss) return;
  const tell = tells[q.timing];
  if (distance > (q.damage ? 22 : 1.85) && fight.arena?.id !== q.id) return;
  if (fight.arena?.id !== q.id)
    fight.arena = { id:q.id, left:tell?.[0] ?? 0, damage:0, misses:0, ready:false };
  const a = fight.arena;
  if (!tell || a.ready) return;
  if (a.left <= 0) {
    if (distance <= 1.85) a.left = tell[0] * (a.slow ? 1.5 : 1);
    return;
  }
  if (--a.left > 0) return;
  if (distance > 1.85) {
    a.ready = true;
    return;
  }
  a.misses++;
  if (q.boss === 'B02' && side[7] === 'ChoiceB' && !fight.lineUsed) {
    fight.lineUsed = true;
    return 'Rescue line · no injury';
  }
  fight.hp = Math.max(0, fight.hp - 15);
  fight.hurt = 42;
  return q.boss === 'B02' ? 'Ladder · missed grapple −15' : 'Caught · −15';
}

export function weakPoint(q, fight, shot, visible) {
  if (!q?.damage || fight.arena?.id !== q.id || !visible) return false;
  const a = fight.arena;
  const cap = q.boss === 'B02' && a.damage < 90 ? 90 : q.damage;
  a.damage = Math.min(cap, a.damage + shot.damage * shot.rounds_fired);
  return true;
}

export function exposeLane(q, fight, side, solid) {
  if (!['port','starboard'].includes(q.id) || (q.id === 'port' && side[7] === 'ChoiceA')) return;
  if (fight.walkers.length >= 18) return;
  for (const dx of [-6,6,-9,9]) {
    if (solid(q.x + dx,q.z)) continue;
    const w = spawn('Wader',fight.walkers.length,q.x + dx,q.z,12);
    fight.wave ??= {id:'B02-'+q.id,x:q.x,z:q.z};
    fight.walkers.push({...w,home:[w.x,w.z],memory:180});
    break;
  }
}

// The tug covers a missed jump. Otherwise walk the released coach along the siding.
export function advanceCoach(fight,player,start,end) {
  const x=fight.coachX ?? start.x;
  if (Math.abs(player.z-start.z)>1.85 || Math.abs(player.x-x)>1.85) return;
  fight.coachX=Math.min(end.x,x+0.045,Math.max(x,player.x+0.7));
}

// Stay behind the courier until he clears the points. A close approach drops the punch.
export function shadowCourier(fight,player,q) {
  const trail=fight.courier ??= { x:q.x-7,z:q.z, spotted:false };
  const d=Math.hypot(player.x-trail.x,player.z-trail.z);
  if (d>14 || trail.x>=q.x) return;
  if (d<2) trail.spotted=true;
  trail.x=Math.min(q.x,trail.x+(trail.spotted ? 0.106 : 0.037));
}
