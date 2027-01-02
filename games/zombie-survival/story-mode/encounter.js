import { resolveWeaponProfile } from './weapon-profiles.js';
import { restorePeople } from './people-p06.js';
import { specs, spawn, advance, hear, bins, impact, mobility, waypoint } from './infected-p05.js';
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
    ? { lastMuzzle: t.lastMuzzle, skipMark: t.skipMark, lastImpact: t.lastImpact, lastBallistic: t.lastBallistic }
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
    (data.clearedWaves ? (!Array.isArray(data.clearedWaves) || data.walkers.length>18 ||
      (data.walkers.length && !point(data.wave))) : data.walkers.length !== spawns.length) ||
    !data.walkers.every(
      (w) =>
        w &&
        matches({ kind: 'Walker', id: 0, ...w }, fresh.walkers[0]) &&
        (data.clearedWaves ? (Object.hasOwn(specs,w.kind) && Array.isArray(w.home) &&
          w.home.length===2 && w.home.every(Number.isFinite)) : (w.kind == null || w.kind === 'Walker')) &&
        point(w.goal) &&
        (!w.memory || w.goal),
    )
  )
    return fresh;
  const validItem = q => q && /^IC(05|06|07|34|52|53|54|55)$/.test(q.id) &&
    [q.x,q.y,q.z].every(Number.isFinite);
  if (!Array.isArray(data.utilities)) delete data.utilities;
  else data.utilities = data.utilities.filter(e => validItem(e) && Number.isInteger(e.life) && e.life > 0 && e.life <= 1800).slice(-24);
  const q = data.projectile;
  if (!validItem(q) || ![q.vx,q.vy,q.vz,q.age].every(Number.isFinite)) delete data.projectile;
  delete data.impacts;
  if (!point(data.hornCrowdPos ?? null)) delete data.hornCrowdPos;
  if (data.downDeer) data.downDeer = Object.fromEntries(Object.entries(data.downDeer)
    .filter(([,tick])=>Number.isSafeInteger(tick) && tick>=0 && tick<=data.ticks));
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

// World-space target bone intervals matching combat-p04.js classifyHitZone (metres above foot ground).
export const TARGET_BONES = {
  standing: { feet: 0.0, legsTop: 0.85, torsoTop: 1.5, headTop: 1.9 },
  staggered: { feet: 0.0, legsTop: 0.85 * 0.92, torsoTop: 1.5 * 0.92, headTop: 1.9 * 0.92 },
};

/**
 * Measure crosshair-to-impact offset (metres and vertical pixels) at slant or horizontal
 * rangeM on level or sloped ground (slopeHeightM = target ground - shooter ground).
 */
export function measureCrosshairOffset(
  rangeM,
  slopeHeightM = 0,
  {
    sightHeightM = AR30_SIGHT_HEIGHT_M,
    zeroDistM = AR30_ZERO_DIST_M,
    muzzleSpeedMps = AR30_MUZZLE_SPEED_MPS,
    eyeHeightM = 1.6,
    vFovDeg = 48,
    viewportHeightPx = 720,
    isSlantRange = false,
  } = {},
) {
  const horizRangeM = isSlantRange
    ? Math.max(0.01, Math.sqrt(Math.max(0, rangeM * rangeM - slopeHeightM * slopeHeightM)))
    : Math.max(0.01, rangeM);
  const aimPitch = Math.atan2(slopeHeightM, horizRangeM);
  const zeroPitch = opticZeroPitchBallisticRad(sightHeightM, zeroDistM, muzzleSpeedMps);
  const borePitch = aimPitch + zeroPitch;
  const origin = { x: 0, y: eyeHeightM - sightHeightM, z: 0 };
  const velocity = {
    x: 0,
    y: muzzleSpeedMps * Math.sin(borePitch),
    z: muzzleSpeedMps * Math.cos(borePitch),
  };
  const hit = sweepBallisticToDistance(origin, velocity, horizRangeM, 4);
  const lineOfSightY = eyeHeightM + Math.tan(aimPitch) * horizRangeM;
  const offsetM = hit ? hit.y - lineOfSightY : 0;
  const vFovRad = (vFovDeg * Math.PI) / 180;
  const offsetPx =
    (Math.tan(Math.atan2(offsetM, horizRangeM)) / Math.tan(vFovRad * 0.5)) * (viewportHeightPx * 0.5);
  return { rangeM, horizRangeM, slopeHeightM, aimPitchRad: aimPitch, offsetM, offsetPx, vFovDeg, viewportHeightPx };
}

export function combat(s, p, key, solid, unlocked, eyeHeightM = 1.6, engine = null, targetGroundFn = null, trace = null) {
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
  const shooterGroundY = typeof targetGroundFn === 'function' ? targetGroundFn(p.x, p.z, p) : (p.y ?? 0);
  const profile = resolveWeaponProfile(engine?.weapon_id);
  const muzzleSpeed = profile.muzzleSpeedMps ?? AR30_MUZZLE_SPEED_MPS;
  const sightHeight = profile.sightHeightM ?? AR30_SIGHT_HEIGHT_M;
  const zero = profile.zeroDistM ?? AR30_ZERO_DIST_M;
  const range = shot ? Math.max(65,engine?.range ?? 0) : knock ? 14 : 2.4;
  if (!shot && !knock) fx.melee.beginSwing();
  const shotVelocity = shot
    ? (() => {
        const borePitch = p.pitch + opticZeroPitchBallisticRad(sightHeight,zero,muzzleSpeed);
        const horiz = muzzleSpeed * Math.cos(borePitch);
        return {
          x: Math.sin(p.yaw) * horiz,
          y: muzzleSpeed * Math.sin(borePitch),
          z: Math.cos(p.yaw) * horiz,
        };
      })()
    : null;
  const shotOrigin = shot ? { x: p.x, y: shooterGroundY + eyeHeightM - sightHeight, z: p.z } : null;
  const ballisticAt = (distM) => {
    if (!shot || distM <= 0) return null;
    const hit = sweepBallisticToDistance(shotOrigin, shotVelocity, distM, 4);
    if (!hit) return null;
    const lineOfSightY = shooterGroundY + eyeHeightM + Math.tan(p.pitch) * distM;
    return {
      distanceM: distM,
      impactY: hit.y,
      dropM: hit.y - lineOfSightY,
      hit,
    };
  };
  const targetGroundAt = (w) => (typeof targetGroundFn === 'function' ? targetGroundFn(w.x, w.z, w) : (w.y ?? 0));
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
        const targetBaseY = targetGroundAt(w);
        // Convert world-space impact height into target-local bone space.
        const localImpactY = arc
          ? arc.impactY - targetBaseY
          : shooterGroundY + eyeHeightM + Math.tan(p.pitch) * d - targetBaseY;
        const zone = classifyHitZone(Math.abs(Math.sin(angle)) * d, localImpactY, w.windup ? 'staggered' : 'standing');
        if (zone === 'Miss') return false;
        const energy = shotEnergy(p, w, solid);
        energies.set(w, energy);
        return energy > 0;
      }
      return clear(p, w, solid);
    })
    .sort((a, b) => distance(a, p) - distance(b, p));
  const surface = shot && trace?.(targets.length ? distance(targets[0],p) : range, ballisticAt);
  if (surface) {
    if (surface.kind==='deer' || surface.kind==='earth') targets.length=0;
    if (surface.kind!=='deer') s.impacts=[...(s.impacts ?? []).slice(-7),surface];
  }
  if (shot) {
    if (!engine) s.rounds--;
    s.shot = 6;
    fx.shotSeq += 1;
    fx.lastMuzzle = fx.muzzle.emit(fx.shotSeq);
    fx.skipMark = targets.length>0 || ['deer','bark','earth'].includes(surface?.kind);
    fx.lastImpact = targets.length || surface?.kind==='deer' ? lookupImpactResponse('flesh') : null;
    fx.lastBallistic = ballisticAt(targets.length ? distance(targets[0], p) : surface?.distance ?? zero);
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
    const wasWindup = Boolean(w.windup);
    const bones = wasWindup ? TARGET_BONES.staggered : TARGET_BONES.standing;
    const energy = energies.get(w) ?? 1;
    // Approximate the pellet group that stays on target as its spread grows.
    const pellets = engine?.pellets ?? 1;
    const hits = pellets > 1 ? Math.max(1,Math.round(pellets*Math.min(1,6/distance(w,p))**2)) : 1;
    const count = hits * (engine?.rounds_fired || 1);
    const base = shot ? (engine?.damage ?? (wasWindup ? 82 : 42)) * energy * count : knock ? 28 : 8;
    const d = distance(w, p);
    const targetBaseY = targetGroundAt(w);
    const localHeight = shot ? (ballisticAt(d)?.impactY ?? targetBaseY + 1.2) - targetBaseY : 1.2;
    const offset = Math.abs(Math.sin(Math.atan2(w.x - p.x, w.z - p.z) - p.yaw)) * d;
    const zone = shot ? classifyHitZone(offset, localHeight, wasWindup ? 'staggered' : 'standing') : 'Torso';
    if (shot) feedback = (energy < 1 ? 'Through cover · ' : '') + (zone === 'Head' ? 'Headshot · ' : '');
    const outcome = applyDamage(base, zone, 0, 0, w.hp, false);
    w.hp = Math.round(outcome.healthRemaining);
    w.stun = shot ? 14 : knock ? 120 : 50;
    w.windup = 0;
    impact(w, p, base, zone === 'Limb' ? (localHeight < bones.legsTop ? 'leg' : 'arm') : null);
  }
  return targets.length
    ? feedback + 'Hit · ' + Math.max(0, targets[0].hp) + ' HP'
    : shot
      ? ({deer:'Deer down',bark:'Bark',timber:'Timber',masonry:'Stone'}[surface?.kind] ?? 'Shot')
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
  const player = { ...p, smoke: s.smoke || s.utilities?.some(e =>
    e.id === 'IC06' && distance(p,e) < 4 && clear(p,e,solid)) };
  // Reserve attack slots for actors already winding up before admitting new ones.
  const attackers = s.wave ? s.walkers.filter(w=>w.hp>0 && !w.stun)
    .sort((a,b)=>Number(!!(b.windup||b.dash))-Number(!!(a.windup||a.dash)) ||
      distance(a,p)-distance(b,p)) : null;
  const nearby = attackers?.filter(w=>distance(w,p)<=6).slice(0,2);
  const special = attackers?.find(w=>w.kind!=='Walker' && distance(w,p)>6);
  for (const [i, w] of s.walkers.entries()) {
    if (w.hp <= 0) continue;
    if (distance(w, p) > 65 && !w.memory && !w.stun && !w.windup) continue;
    if (attackers && !w.stun && !w.windup && !w.dash &&
        (distance(w,p)<=6 ? !nearby.includes(w) : w.kind!=='Walker' && w!==special)) {
      w.pose='Idle';
      continue;
    }
    const { visible: sees, damage, target } = advance(w, player, s.walkers, solid);
    if(w.kind==='Sleeper' && !w.awake && !w.windup) continue;
    if (damage && !s.hurt) {
      const absorbed=Math.min(damage,s.armor || 0);
      if (absorbed) s.armor-=absorbed;
      s.hp = Math.max(0, s.hp - damage + absorbed);
      s.hurt = 42;
    }
    if (!target && (w.stun || w.windup)) continue;
    const [x, z] = w.home ?? spawns[i];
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
    const speed = ((sees || w.memory || atLadder ? specs[w.kind??"Walker"].speed : 0.55) * mobility(w)) / 60;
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
