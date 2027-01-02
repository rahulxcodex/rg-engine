import { approvedTake, spokenLines } from './voice-p06.js';
// West Road presentation and movement. Opening actions remain the only item commits.
import { waypoint } from './infected-p05.js';

export const roster = ['CAST_Inez_Tal', 'CAST_Deni_Vale', 'WITNESS_Ladder'];
export const followers = [
  'Ana', 'Inez', 'Saye', 'Bo', 'Min', 'Deni', 'Nara', 'Rafi', 'Ota',
  'Bela', 'Kim', 'Sal', 'Pavel', 'Mira', 'Yara', 'Vik', 'Eda', 'Yun', 'Tavi',
];
export const orders = ['Wait', 'Come', 'CoverDoor', 'Return'];
const hatch = { x: 954.5, z: 960.5 };
const exits = [
  { x: 954.5, z: 957.5 },
  { x: 959, z: 957.5 },
  { x: 959, z: 966 },
];
const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const point = (q) => q && Number.isFinite(q.x) && Number.isFinite(q.z);
const copy = ({ x, z }) => ({ x, z });
const activeFollower = (s, companion) =>
  followers.includes(companion) ? companion : followers.includes(s.companion) ? s.companion : 'Inez';

export function restorePeople(s) {
  if (!point(s.escort)) delete s.escort;
  if (!followers.includes(s.companion)) delete s.companion;
  if (!orders.includes(s.order) || !point(s.rally)) {
    delete s.order;
    delete s.rally;
  }
  if (!Number.isInteger(s.waypoint) || s.waypoint < 0) delete s.waypoint;
  if (
    !Array.isArray(s.cues) ||
    !s.cues.every(
      (c) =>
        typeof c?.text === 'string' &&
        Number.isInteger(c.cursor) &&
        c.cursor >= 0 &&
        c.cursor < duration(c),
    )
  )
    delete s.cues;
  if (
    !Array.isArray(s.mood) ||
    s.mood.length !== roster.length ||
    !s.mood.every((m) =>
      ['fear', 'relief', 'trust'].every((k) => Number.isFinite(m?.[k]) && m[k] >= 0 && m[k] <= 1),
    )
  )
    delete s.mood;
  return s;
}

export function issue(s, order, step, companion) {
  if (step < 6 || step > 8 || !orders.includes(order)) return false;
  const name = activeFollower(s, companion);
  const q = (s.escort ??= copy(hatch));
  s.order = order;
  s.rally = copy(
    order === 'Return'
      ? hatch
      : order === 'CoverDoor'
        ? dist(q, exits[2]) < dist(q, exits[0])
          ? exits[2]
          : exits[0]
        : q,
  );
  if (order === 'Return') s.reverse = Math.min(s.waypoint ?? 0, exits.length) - 1;
  else delete s.reverse;
  const index = orders.indexOf(order);
  enqueue(s, 'escort_order', 'Lev · ' + ['Wait here.', 'With me.', 'Watch that door.', 'Back to shelter.'][index] +
    '\n' + name + ' · ' + ['I’ll wait.', 'On your left.', 'I’ve got the door.', 'See you at the cot.'][index], order);
  s.signal = 60;
  s.stuck = 0;
  return true;
}

export function follow(s, step, player, pad, world, solid, companion) {
  s.moving = false;
  if (step < 6 || step > 10) return;
  const name = activeFollower(s, companion);
  const q = (s.escort ??= copy(hatch));
  const order = s.order ?? 'Come';
  const down = Boolean(s.injured || s.recovering);
  if (down !== Boolean(s.escortDown)) {
    s.escortDown = down;
    enqueue(s, 'escort_health', down ? name + ' · Down here. Give me a hand.' : name + ' · All right. Slow for a minute.');
  }
  if (order === 'Wait' || s.recovering) return;
  const index = s.waypoint ?? 0;
  const back = order === 'Return' && exits[s.reverse];
  if (order === 'CoverDoor' && index < 3 && dist(s.rally, exits[2]) < 0.1) {
    // Approach the outer doorway through the clinic corridor.
    if (dist(q, exits[index]) < 0.25) s.waypoint = index + 1;
  }
  const outerDoor = order === 'CoverDoor' && dist(s.rally, exits[2]) < 0.1;
  const next =
    back ||
    (order === 'Come'
      ? (exits[index] ?? (step >= 8 ? pad : player))
      : outerDoor
        ? (exits[s.waypoint ?? 0] ?? s.rally)
        : s.rally);
  if (dist(q, next) < (next === player ? 2 : 0.25)) {
    if (back) s.waypoint = s.reverse--;
    else if (order === 'Come' && next === exits[index]) s.waypoint = index + 1;
    s.stuck = 0;
    return;
  }
  // Yield the narrow doorway to Lev or an occupied walker capsule.
  const occupied = (x, z) =>
    solid(x, z) ||
    Math.hypot(player.x - x, player.z - z) < 0.48 ||
    s.walkers.some((w) => w.hp > 0 && Math.hypot(w.x - x, w.z - z) < 0.46);
  const target = s.stuck >= 12 ? waypoint(q, next, occupied, s.ticks, 0) : next;
  const stride = Math.min(1, (s.injured ? 0.038 : 0.076) / Math.max(0.001, dist(q, target)));
  const before = copy(q);
  world.move(q, (target.x - q.x) * stride, (target.z - q.z) * stride, occupied);
  s.moving = dist(before, q) > 0.001;
  if (s.stuck === 60) enqueue(s, 'escort_blocked', name + ' · I can’t get a shoulder through.');
  if (s.moving) s.heading = Math.atan2(q.x - before.x, before.z - q.z);
  s.stuck = s.moving && target === next ? 0 : (s.stuck ?? 0) + 1;
  if (s.moving && order === 'CoverDoor') {
    if (dist(q, hatch) < 0.3) s.waypoint = 0;
    exits.forEach((door, i) => {
      if (dist(q, door) < 0.3) s.waypoint = i + 1;
    });
  }
}

const duration = (c) =>
  Math.max(240, c.text.length * 4, Math.ceil((approvedTake(c)?.durationMs ?? 0) * 0.06));
export function enqueue(s, id, text, branch, takeId) {
  const lines = spokenLines(text, takeId);
  const captions = lines.some(line => line.take) ? lines : [{ text }];
  for (const caption of captions) {
    const cue = { id, text: caption.text, cursor: 0 };
    if (branch) cue.branch = branch;
    if (caption.take) {
      cue.speaker = caption.take.speaker;
      cue.takeId = caption.take.id;
      if (caption.text.startsWith('PA,')) cue.channel = 'pa';
      else if (['ana_call', 'supervised_call', 'exchange_mill', 'exchange_switch', 'exchange_ridge'].includes(id))
        cue.channel = 'telephone';
      else if (id === 'speaker_order_answers' || /^vo_m40c_(list_.*_1913|cable_.*_1930_[345])/.test(cue.takeId))
        cue.channel = 'radio';
    }
    (s.cues ??= []).push(cue);
  }
}
export function enqueueHud(s, id, text, branch) {
  if (!text) return;
  const cue = { id, text, cursor: 0, silent: true };
  if (branch) cue.branch = branch;
  (s.cues ??= []).push(cue);
}
export function advancePeople(s, positions, clear) {
  if (s.signal > 0 && !s.shot) s.signal--;
  const cue = s.cues?.[0];
  if (cue && !s.hurt && ++cue.cursor >= duration(cue)) s.cues.shift();
  s.mood ??= roster.map(() => ({ fear: 0, relief: 0, trust: 0 }));
  positions.forEach((p, i) => {
    const m = s.mood[i];
    const enemy = s.walkers.find((w) => w.hp > 0 && dist(w, p) < 7 && clear(p, w));
    const threat = !!enemy;
    m.action = enemy
      ? tactics(
          p,
          enemy,
          positions.filter((a) => a !== p),
          [],
          clear,
        ).action
      : 'idle';
    m.fear += ((threat ? 1 : 0) - m.fear) * (threat ? 0.09 : 0.009);
    m.relief += ((!threat ? m.fear : 0) - m.relief) * 0.04;
    m.trust += ((i === 0 && s.signal ? 1 : 0) - m.trust) * (s.signal ? 0.04 : 0.0005);
  });
}

export function castPositions(s, opening, ladder) {
  return [
    s.escort ?? hatch,
    opening.step < 15
      ? { x: 988, z: 1005 }
      : opening.stranded
        ? { x: 1679, z: 1397 }
        : { x: 1676, z: 1398 },
    ladder,
  ];
}

// Fixture clock in local minutes. Mission contacts always staff their field station.
export function routine(minutes, mission = false) {
  const h = (minutes % 1440) / 60;
  if (mission) return { activity: 'work', service: 'field' };
  if (h < 6 || h >= 21) return { activity: 'rest', service: 'bell' };
  if (h < 7 || (h >= 18 && h < 19)) return { activity: 'travel', service: 'phone' };
  if ((h >= 12 && h < 13) || h >= 19) return { activity: 'food', service: 'refuge' };
  return { activity: 'work', service: 'base' };
}

export function tactics(actor, enemy, allies, cover, clear) {
  const safe =
    clear(actor, enemy) &&
    !allies.some((a) => {
      const dx = enemy.x - actor.x,
        dz = enemy.z - actor.z;
      const t = Math.max(
        0,
        Math.min(1, ((a.x - actor.x) * dx + (a.z - actor.z) * dz) / (dx * dx + dz * dz || 1)),
      );
      return Math.hypot(actor.x + t * dx - a.x, actor.z + t * dz - a.z) < 0.45;
    });
  const shelter = cover
    .filter((c) => !c.reserved && clear(actor, c) && !clear(enemy, c))
    .sort((a, b) => dist(actor, a) - dist(actor, b))[0];
  const aid = allies.find((a) => a.injured && clear(actor, a));
  return [
    { action: 'retreat', score: actor.injured || dist(actor, enemy) < 2 ? 6 : 1 },
    { action: 'cover', score: shelter ? 5 : 0, target: shelter },
    { action: 'assist', score: aid ? 4 : 0, target: aid },
    { action: 'fire', score: actor.armed && safe ? 3 : 0, target: enemy },
  ].sort((a, b) => b.score - a.score)[0];
}
