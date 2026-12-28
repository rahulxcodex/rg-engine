// Metres, north positive. All countdowns use 60 Hz simulation ticks.
import {
  applyDamage,
  classifyHitZone,
  createMeleeSwingTracker,
  createMuzzleEffectEmitter,
  lookupImpactResponse,
  opticZeroPitchBallisticRad,
  sweepBallisticToDistance,
} from './combat-p04.js';

const AR30_MUZZLE_SPEED_MPS = 850;
const AR30_SIGHT_HEIGHT_M = 0.06;
const AR30_ZERO_DIST_M = 50;
const AR30_ZERO_PITCH_RAD = opticZeroPitchBallisticRad(
  AR30_SIGHT_HEIGHT_M,
  AR30_ZERO_DIST_M,
  AR30_MUZZLE_SPEED_MPS,
);

const transientByEncounter = new WeakMap();
function getTransient(s) {
  let t = transientByEncounter.get(s);
  if (!t) {
    t = {
      shotSeq: 0,
      muzzle: createMuzzleEffectEmitter(),
      melee: createMeleeSwingTracker(),
      lastMuzzle: null,
      lastImpact: null,
      lastBallistic: null,
    };
    transientByEncounter.set(s, t);
  }
  return t;
}
export function getLastCombatEffect(s) {
  const t = transientByEncounter.get(s);
  return t
    ? { lastMuzzle: t.lastMuzzle, lastImpact: t.lastImpact, lastBallistic: t.lastBallistic }
    : { lastMuzzle: null, lastImpact: null, lastBallistic: null };
}

export const distance = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const spawns = [
  [945, 974],
  [947, 983],
  [950, 981],
  [964, 963],
  [979, 984],
  [983, 982],
  [982, 987],
  [1676, 1394],
  [1675, 1397],
  [1673, 1395],
];
export const ladder = { x: 1677, z: 1396 };
export function encounter() {
  return {
    ticks: 0,
    lines: 0,
    speaker: '',
    hp: 100,
    rounds: 30,
    reserve: 90,
    reload: 0,
    charge: 0,
    cooldown: 0,
    smoke: 0,
    crawl: 0,
    hurt: 0,
    danger: 0,
    shot: 0,
    pulse: 0,
    noise: null,
    walkers: spawns.map(([x, z]) => ({
      x,
      z,
      hp: 82,
      windup: 0,
      stun: 0,
      memory: 0,
      yaw: 0,
      pose: 'Idle',
      goal: null,
    })),
  };
}
export function restoreEncounter(data) {
  const fresh = encounter();
  const matches = (a, b) =>
    a &&
    Object.keys(b).every((k) =>
      typeof b[k] === 'number' ? Number.isFinite(a[k]) : typeof a[k] === typeof b[k],
    );
  const point = (p) => p === null || matches(p, { x: 0, z: 0 });
  if (
    !matches(data, fresh) ||
    !point(data.noise) ||
    !Array.isArray(data.walkers) ||
    data.walkers.length !== spawns.length ||
    !data.walkers.every((w) => matches(w, fresh.walkers[0]) && point(w.goal) && (!w.memory || w.goal))
  )
    return fresh;
  return data;
}
export function clear(a, b, solid) {
  const n = Math.ceil(distance(a, b) * 5);
  for (let i = 1; i < n; i++)
    if (solid(a.x + ((b.x - a.x) * i) / n, a.z + ((b.z - a.z) * i) / n)) return false;
  return true;
}
export function sound(s, pos, radius) {
  s.noise = { x: pos.x, z: pos.z };
  s.pulse = 180;
  for (const w of s.walkers)
    if (w.hp > 0 && distance(w, pos) < radius) {
      w.goal = s.noise;
      w.memory = 720;
    }
}
export function combat(s, p, key, solid, unlocked, eyeHeightM = 1.6) {
  if (s.hp <= 0 || s.reload || s.cooldown) return;
  const fx = getTransient(s);
  if (key === 'KeyR') {
    if (s.rounds >= 30 || !s.reserve) return;
    s.reload = 96;
    return 'Reloading';
  }
  const knock = key === 'KeyV',
    shot = key === 'KeyF';
  if (knock && (!unlocked || s.charge < 20)) return 'Knock unavailable';
  if (shot && !s.rounds) {
    fx.lastMuzzle = fx.muzzle.emit(null);
    return 'R · Reload';
  }
  const range = shot ? 65 : knock ? 14 : 2.4;
  if (!shot && !knock) fx.melee.beginSwing();
  const shotVelocity = shot
    ? (() => {
        const borePitch = p.pitch + AR30_ZERO_PITCH_RAD;
        const horiz = AR30_MUZZLE_SPEED_MPS * Math.cos(borePitch);
        return {
          x: Math.sin(p.yaw) * horiz,
          y: AR30_MUZZLE_SPEED_MPS * Math.sin(borePitch),
          z: Math.cos(p.yaw) * horiz,
        };
      })()
    : null;
  const shotOrigin = shot ? { x: p.x, y: eyeHeightM - AR30_SIGHT_HEIGHT_M, z: p.z } : null;
  const ballisticAt = (distM) => {
    if (!shot || distM <= 0) return null;
    const hit = sweepBallisticToDistance(shotOrigin, shotVelocity, distM, 4);
    if (!hit) return null;
    return {
      distanceM: distM,
      impactY: hit.y,
      dropM: hit.y - (shotOrigin.y + Math.tan(p.pitch) * distM),
      hit,
    };
  };
  const targets = s.walkers
    .filter((w) => {
      const d = distance(w, p),
        angle = Math.atan2(w.x - p.x, w.z - p.z) - p.yaw;
      if (
        w.hp <= 0 ||
        d > range ||
        Math.cos(angle) <= 0 ||
        Math.abs(Math.sin(angle)) * d >= (shot ? 0.43 : 0.7 + d * 0.24)
      ) {
        return false;
      }
      if (shot) {
        const arc = ballisticAt(d);
        const yOff = arc ? arc.impactY - 0.9 : Math.tan(p.pitch) * d + 0.7;
        if (Math.abs(yOff) >= 1) return false;
      }
      return clear(p, w, solid);
    })
    .sort((a, b) => distance(a, p) - distance(b, p));
  if (shot) {
    s.rounds--;
    s.shot = 6;
    fx.shotSeq += 1;
    fx.lastMuzzle = fx.muzzle.emit(fx.shotSeq);
    fx.lastImpact = targets.length ? lookupImpactResponse('flesh') : null;
    fx.lastBallistic = ballisticAt(targets.length ? distance(targets[0], p) : AR30_ZERO_DIST_M);
    sound(s, p, 32);
  }
  if (knock) {
    s.charge -= 20;
    sound(s, p, 18);
  }
  s.cooldown = shot ? 9 : knock ? 48 : 30;
  for (const w of knock ? targets : targets.slice(0, 1)) {
    if (!shot && !knock) {
      const id = String(s.walkers.indexOf(w));
      if (!fx.melee.trySweepHit(id, { x: p.x, y: 0, z: p.z }, p.yaw, Math.PI, range + 0.5, { x: w.x, y: 0, z: w.z }, false)) {
        continue;
      }
    }
    const base = shot ? (w.windup ? 82 : 42) : knock ? 28 : 8;
    const zone = shot ? classifyHitZone(0.05, 1.2, w.windup ? 'staggered' : 'standing') : 'Torso';
    const outcome = applyDamage(base, zone === 'Miss' ? 'Torso' : zone, 0, 0, w.hp, false);
    w.hp = Math.round(outcome.healthRemaining);
    w.stun = shot ? 14 : knock ? 120 : 50;
    w.windup = 0;
    w.pose = w.hp <= 0 ? 'Death' : shot ? 'Hit_Front' : 'Stagger';
  }
  return targets.length
    ? 'Hit · ' + Math.max(0, targets[0].hp) + ' HP'
    : shot
      ? 'Shot'
      : knock
        ? 'Knock'
        : 'Shove';
}
export function tick(s, p, world, solid, step) {
  if (s.hp <= 0) return;
  s.ticks++;
  for (const k of ['cooldown', 'crawl', 'hurt', 'smoke', 'shot', 'pulse']) if (s[k]) s[k]--;
  if (s.reload && !--s.reload) {
    const n = Math.min(30 - s.rounds, s.reserve);
    s.rounds += n;
    s.reserve -= n;
  }
  for (const [i, w] of s.walkers.entries()) {
    const d = distance(w, p);
    if (w.hp <= 0 || d > 65) continue;
    if (w.stun) {
      w.stun--;
      continue;
    }
    if (w.memory) w.memory--;
    const sees = d < 9 && !s.smoke && clear(w, p, solid);
    if (w.windup) {
      if (!--w.windup) {
        if (sees && d < 1.7 && !s.hurt) {
          s.hp = Math.max(0, s.hp - 12);
          s.hurt = 42;
        }
        w.stun = 36;
        w.pose = 'Idle';
      }
      continue;
    }
    if (sees && d < 1.38) {
      w.windup = 48;
      w.pose = 'Attack';
      continue;
    }
    const [x, z] = spawns[i];
    const atLadder = i >= 7 && step === 16 && !w.memory;
    if (atLadder && distance(w, ladder) < 2) s.danger++;
    const q = sees
      ? p
      : w.memory
        ? w.goal
        : atLadder
          ? ladder
          : { x: x + Math.sin(s.ticks / 130 + i) * 1.2, z };
    const len = distance(q, w);
    w.pose = len < 0.35 ? 'Idle' : 'Walk';
    if (len < 0.35) continue;
    w.yaw = Math.atan2(q.x - w.x, q.z - w.z);
    const speed = (sees || w.memory || atLadder ? 1.34 : 0.55) / 60;
    world.move(
      w,
      ((q.x - w.x) * speed) / len,
      ((q.z - w.z) * speed) / len,
      (a, b) =>
        solid(a, b) ||
        s.walkers.some(
          (other) => other !== w && other.hp > 0 && Math.hypot(other.x - a, other.z - b) < 0.63,
        ),
    );
  }
}

// A nonempty response keeps the current objective active. A second press
// removes a tested speaker's plate, or compares both returns to the badge.
export function inspectLine(s, id, alternate) {
  if (id === 'badge' && s.lines !== 3) {
    s.lines |= alternate ? 2 : 1;
    return 'Line ' + (alternate ? 3 : 2) + ' · PA, Lev · Clear the square. Proceed to the marked doors.';
  }
  if ((id === 'west' || id === 'east') && s.speaker !== id) {
    s.speaker = id;
    return 'Speaker live · Remove the plate before moving on.';
  }
  return '';
}
