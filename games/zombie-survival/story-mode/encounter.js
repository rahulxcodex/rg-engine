import { restorePeople } from './people-p06.js';
import { spawn, advance, hear, bins, impact, mobility, waypoint } from './infected-p05.js';
// Metres, north positive. All countdowns use 60 Hz simulation ticks.
import {
  applyDamage,
  resolveSurfacePenetration,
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
    walkers: spawns.map(([x, z], i) => spawn('Walker', i, x, z)),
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
    !data.walkers.every(
      (w) =>
        w &&
        matches({ kind: 'Walker', id: 0, ...w }, fresh.walkers[0]) &&
        (w.kind == null || w.kind === 'Walker') &&
        point(w.goal) &&
        (!w.memory || w.goal),
    )
  )
    return fresh;
  return restorePeople(data);
}
export function clear(a, b, solid) {
  const n = Math.ceil(distance(a, b) * 5);
  for (let i = 1; i < n; i++)
    if (solid(a.x + ((b.x - a.x) * i) / n, a.z + ((b.z - a.z) * i) / n)) return false;
  return true;
}
export function sound(s, pos, radius, solid) {
  s.noise = { x: pos.x, z: pos.z };
  s.pulse = 180;
  hear(s.walkers, pos, radius, solid);
}
// Trace one connected, explicitly tagged timber barrier. Unknown solids,
// vehicles and multiple barriers always stop a round. The sampled path
// already accounts for oblique incidence through a thin wall.
export function shotEnergy(a, b, solid) {
  const d = distance(a, b);
  const steps = Math.ceil(d / 0.04);
  let thickness = 0, layer, exited = false;
  for (let i=1; i<steps; i++) {
    const x = a.x + (b.x-a.x)*i/steps, z = a.z + (b.z-a.z)*i/steps;
    if (!solid(x,z)) {
      if (layer) exited = true;
      continue;
    }
    const material = solid.material?.(x,z);
    if (exited || !['timber','glass'].includes(material) || (layer && layer !== material)) return 0;
    layer = material;
    thickness += d/steps;
    if (thickness > 0.4) return 0;
  }
  if (!layer) return 1;
  return resolveSurfacePenetration(layer, thickness, 0, 0.32).retainedEnergyRatio;
}

export function combat(s, p, key, solid, unlocked, eyeHeightM = 1.6, engine = null) {
  if (s.hp <= 0 || (!engine?.fired && (s.reload || s.cooldown))) return;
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
  const energies = new Map();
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
        const zone = classifyHitZone(Math.abs(Math.sin(angle))*d, yOff+0.9,
          w.windup ? 'staggered' : 'standing');
        if (zone === 'Miss') return false;
        const energy = shotEnergy(p, w, solid);
        energies.set(w, energy);
        return energy > 0;
      }
      return clear(p, w, solid);
    })
    .sort((a, b) => distance(a, p) - distance(b, p));
  if (shot) {
    if (!engine) s.rounds--;
    s.shot = 6;
    fx.shotSeq += 1;
    fx.lastMuzzle = fx.muzzle.emit(fx.shotSeq);
    fx.lastImpact = targets.length ? lookupImpactResponse('flesh') : null;
    fx.lastBallistic = ballisticAt(targets.length ? distance(targets[0], p) : AR30_ZERO_DIST_M);
    sound(s, p, engine?.noise ?? 32, solid);
  }
  if (knock) {
    s.charge -= 20;
    sound(s, p, 18, solid);
  }
  s.cooldown = shot ? 9 : knock ? 48 : 30;
  let feedback = '';
  for (const w of knock ? targets : targets.slice(0, 1)) {
    if (!shot && !knock) {
      const id = String(s.walkers.indexOf(w));
      if (
        !fx.melee.trySweepHit(
          id,
          { x: p.x, y: 0, z: p.z },
          p.yaw,
          Math.PI,
          range + 0.5,
          { x: w.x, y: 0, z: w.z },
          false,
        )
      ) {
        continue;
      }
    }
    const energy = energies.get(w) ?? 1;
    const base = shot ? (engine?.damage ?? (w.windup ? 82 : 42)) * energy : knock ? 28 : 8;
    const d = distance(w, p);
    const height = shot ? (ballisticAt(d)?.impactY ?? 1.2) : 1.2;
    const offset = Math.abs(Math.sin(Math.atan2(w.x - p.x, w.z - p.z) - p.yaw)) * d;
    const zone = shot ? classifyHitZone(offset, height, w.windup ? 'staggered' : 'standing') : 'Torso';
    if (shot) feedback = (energy < 1 ? 'Through cover · ' : '') + (zone === 'Head' ? 'Headshot · ' : '');
    const outcome = applyDamage(base, zone, 0, 0, w.hp, false);
    w.hp = Math.round(outcome.healthRemaining);
    w.stun = shot ? 14 : knock ? 120 : 50;
    w.windup = 0;
    impact(w, p, base, zone === 'Limb' ? (height < 0.85 ? 'leg' : 'arm') : null);
  }
  return targets.length
    ? feedback + 'Hit · ' + Math.max(0, targets[0].hp) + ' HP'
    : shot
      ? 'Shot'
      : knock
        ? 'Knock'
        : 'Shove';
}
export function tick(s, p, world, solid, step, engine = false) {
  if (s.hp <= 0) return;
  s.ticks++;
  for (const k of ['cooldown', 'crawl', 'hurt', 'smoke', 'shot', 'pulse']) if (s[k]) s[k]--;
  if (!engine && s.reload && !--s.reload) {
    const n = Math.min(30 - s.rounds, s.reserve);
    s.rounds += n;
    s.reserve -= n;
  }
  const occupied = bins(s.walkers);
  const player = { ...p, smoke: s.smoke };
  for (const [i, w] of s.walkers.entries()) {
    if (w.hp <= 0) continue;
    if (distance(w, p) > 65 && !w.memory && !w.stun && !w.windup) continue;
    const { visible: sees, damage, target } = advance(w, player, s.walkers, solid);
    if (damage && !s.hurt) {
      s.hp = Math.max(0, s.hp - damage);
      s.hurt = 42;
    }
    if (!target && (w.stun || w.windup)) continue;
    const [x, z] = spawns[i];
    const atLadder = i >= 7 && step === 16 && !w.memory;
    if (atLadder && distance(w, ladder) < 2) s.danger++;
    let destination = sees
      ? p
      : w.memory
        ? w.goal
        : atLadder
          ? ladder
          : { x: x + Math.sin(s.ticks / 130 + i) * 1.2, z };
    if (!sees && w.memory && distance(w, w.goal) < 1.5) {
      const angle = (Math.floor(w.memory / 90) * Math.PI) / 2;
      destination = { x: w.goal.x + Math.cos(angle), z: w.goal.z + Math.sin(angle) };
    }
    const q = waypoint(w, destination, solid, s.ticks, i);
    const len = distance(q, w);
    w.pose = len < 0.35 ? 'Idle' : 'Walk';
    if (len < 0.35) continue;
    w.yaw = Math.atan2(q.x - w.x, q.z - w.z);
    const speed = ((sees || w.memory || atLadder ? 1.34 : 0.55) * mobility(w)) / 60;
    world.move(
      w,
      ((q.x - w.x) * speed) / len,
      ((q.z - w.z) * speed) / len,
      (a, b) => solid(a, b) || occupied(w, a, b),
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
