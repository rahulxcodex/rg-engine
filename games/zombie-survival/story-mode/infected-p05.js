// Fixed-step infected simulation. Distances in metres, clocks in 60 Hz ticks.
const rows = [
  ['Walker', 1, 82, 1.34, 12, 48, 'reach'],
  ['Runner', 3, 65, 3.32, 16, 33, 'plant'],
  ['Breaker', 4, 115, 1.6, 20, 60, 'test'],
  ['Brute', 6, 220, 0.99, 28, 90, 'shoulder'],
  ['Wader', 10, 90, 2, 14, 60, 'breach'],
  ['Listener', 13, 74, 1.9, 18, 36, 'click'],
  ['Sleeper', 17, 52, 2.4, 10, 108, 'rise'],
  ['Clinger', 19, 68, 2.1, 17, 72, 'grip'],
  ['BellCarrier', 26, 126, 1.8, 12, 120, 'shake'],
  ['Shadow', 26, 138, 2.6, 21, 60, 'lunge'],
];
export const specs = Object.fromEntries(
  rows.map(([kind, debut, hp, speed, damage, ticks, tell]) => [
    kind,
    { debut, hp, speed, damage, ticks, tell },
  ]),
);
export function spawn(kind, id, x, z, mission = 1) {
  if (!specs[kind] || specs[kind].debut > mission) throw RangeError('Unavailable infected');
  return {
    kind,
    id,
    x,
    z,
    hp: specs[kind].hp,
    windup: 0,
    stun: 0,
    memory: 0,
    yaw: 0,
    pose: 'Idle',
    goal: null,
  };
}
const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const point = ({ x, z }) => ({ x, z });
const open = () => false;
function ray(a, b, solid, height) {
  let loss = 1,
    inside = false;
  const n = Math.ceil(dist(a, b) * 6);
  for (let i = 1; i < n; i++) {
    const t = i / n,
      wall = solid(a.x + (b.x - a.x) * t, a.z + (b.z - a.z) * t, 1.6 + (height - 1.6) * t);
    if (wall && height) return 0;
    if (wall && !inside) loss *= wall.loss ?? 0.5;
    inside = !!wall;
  }
  return loss;
}
export function sees(w, p, solid = open) {
  const d = dist(w, p);
  const range = p.lamp ? 35 : (p.night ? 18 : 32) * (p.crouched && p.shade ? 0.5 : 1);
  if (
    p.smoke ||
    d > range ||
    ((w.kind === 'Listener' ||
      Math.cos(Math.atan2(p.x - w.x, p.z - w.z) - w.yaw) < Math.cos((50 * Math.PI) / 180)) &&
      d > 1.38)
  )
    return false;
  return !!(ray(w, p, solid, p.crouched ? 1 : 1.65) || ray(w, p, solid, p.crouched ? 0.6 : 1));
}
export function remember(w, p) {
  w.goal = point(p);
  w.memory = 720;
}
export function hear(actors, pos, radius, solid = open) {
  for (const w of actors) {
    const d = dist(w, pos);
    if (w.hp <= 0 || d > radius) continue;
    const strength = radius * ray(w, pos, solid, 0) * (pos.rain ? 0.75 : 1) - d;
    if (strength < 0 || strength < (w.strength ?? 0)) continue;
    remember(w, pos);
    w.strength = strength;
    w.heard = true;
  }
}
export function impact(w, source, force, limb) {
  const angle = Math.atan2(source.x - w.x, source.z - w.z) - w.yaw;
  w.hit = ['Front', 'Right', 'Back', 'Left'][((Math.round(angle / (Math.PI / 2)) % 4) + 4) % 4];
  w.force = force;
  w.windup = 0;
  w.dash = 0;
  w.pulling = false;
  w.tell = null;
  if (limb) w[limb] = true;
  w.pose = w.hp <= 0 ? 'Death' : w.hit === 'Back' ? 'Stagger' : 'Hit_' + w.hit;
}
export function mobility(w) {
  return w.leg ? 0.55 : 1;
}
export function damage(w) {
  return Math.round(specs[w.kind ?? 'Walker'].damage * (w.arm ? 0.5 : 1));
}
export function bins(actors) {
  const cells = new Map(),
    key = (x, z) => x + ',' + z;
  for (const a of actors)
    if (a.hp > 0) {
      const k = key(Math.floor(a.x), Math.floor(a.z));
      if (!cells.has(k)) cells.set(k, []);
      cells.get(k).push(a);
    }
  return (w, x, z) => {
    for (let i = Math.floor(x) - 1; i <= Math.floor(x) + 1; i++)
      for (let j = Math.floor(z) - 1; j <= Math.floor(z) + 1; j++)
        if (cells.get(key(i, j))?.some((a) => a !== w && Math.hypot(a.x - x, a.z - z) < 0.63))
          return true;
    return false;
  };
}
// Bake square floor polygons. Link state is read at traversal time so doors can close mid-route.
export function floor(width, height, solid, links = []) {
  const cells = new Map();
  for (let x = 0; x < width; x++)
    for (let z = 0; z < height; z++) if (!solid(x, z)) cells.set(x + z * width, { x, z, edges: [] });
  for (const [id, c] of cells) {
    for (const n of [id - 1, id + 1, id - width, id + width]) {
      const b = cells.get(n);
      if (b && dist(c, b) === 1) c.edges.push({ to: n });
    }
  }
  for (const l of links) cells.get(l.from).edges.push(l);
  return (from, to, kind) => {
    const queue = [from],
      prev = new Map([[from, null]]);
    for (const id of queue) {
      if (id === to) {
        const path = [];
        for (let n = id; n !== from; n = prev.get(n)) path.unshift(cells.get(n));
        return path;
      }
      for (const e of cells.get(id)?.edges ?? []) {
        if (prev.has(e.to) || e.closed || !cells.has(e.to) || (e.kinds && !e.kinds.includes(kind)))
          continue;
        prev.set(e.to, id);
        queue.push(e.to);
      }
    }
    return null;
  };
}
export function migrate(actors, id, sector, lane, viewer, visible, budget = 18) {
  const w = actors.find((a) => a.id === id);
  if (
    !w ||
    w.hp <= 0 ||
    visible(w) ||
    visible(lane) ||
    dist(lane, viewer) < 30 ||
    lane.sealed ||
    lane.cleared ||
    actors.filter((a) => a.sector === sector && a.hp > 0).length >= budget
  )
    return false;
  Object.assign(w, point(lane), { sector, memory: 0, goal: null, windup: 0, dash: 0 });
  return true;
}
// Both the campaign and the isolated arena use the same attack clock.
export function advance(w, p, actors, solid = open, env = {}) {
  const k = w.kind ?? 'Walker',
    spec = specs[k],
    d = dist(w, p);
  const visible = sees(w, p, solid);
  const result = { visible, damage: 0 };
  const finish = (hit = false) => {
    w.windup = w.dash = 0;
    w.tell = null;
    w.stun = 36;
    w.pose = hit ? 'Idle' : 'Stagger';
    w.last = hit ? 'contact' : 'miss';
    if (hit) {
      result.damage = damage(w);
      w.pulling = k === 'Wader';
    }
    return result;
  };
  if (w.memory && !--w.memory) w.goal = null;
  w.strength = 0;
  if (w.pulling && (!p.deep || p.brace || d > 2)) w.pulling = false;
  if (w.stun) {
    w.stun--;
    w.windup = w.dash = 0;
    w.tell = null;
    return result;
  }
  if (k === 'Shadow' && p.reflective) {
    w.windup = w.dash = 0;
    w.tell = null;
    result.target = env.shade;
    return result;
  }
  if (k === 'Wader' && (!p.deep || p.brace)) {
    w.windup = 0;
    w.tell = null;
    return result;
  }
  if (k === 'Clinger' && w.broken && !w.grounded) {
    w.grounded = true;
    return finish();
  }
  if (visible) remember(w, p);
  if (w.dash) {
    const step = (spec.speed * (k === 'Brute' ? 5 : 1) * mobility(w)) / 60;
    const x = w.x + Math.sin(w.yaw) * step,
      z = w.z + Math.cos(w.yaw) * step;
    if (solid(x, z)) return finish();
    w.x = x;
    w.z = z;
    if (dist(w, p) < 0.85 && ray(w, p, solid, 1)) return finish(true);
    if (!--w.dash) return finish();
    return result;
  }
  if (w.windup) {
    w.windup--;
    if (w.tell === 'grip' && w.windup === 42) w.tell = 'shadow';
    if (w.tell === 'test' && [40, 20].includes(w.windup)) w.tests++;
    if (w.tell === 'click' && w.windup === 18) w.clicks++;
    if (w.windup) return result;
    if (w.tell === 'test') {
      if (env.door?.weak && env.door.closed && dist(w, env.door) < 1.7 && w.tests === 2)
        env.door.closed = false;
      return finish();
    }
    if (w.tell === 'shake') {
      if (!w.disabled)
        hear(
          actors.filter((a) => a.kind === 'Walker'),
          w,
          45,
          solid,
        );
      w.rang = true;
      return finish();
    }
    if (w.tell === 'rise') {
      w.awake = true;
      w.tell = null;
      return result;
    }
    if (w.tell === 'click') {
      w.heard = false;
      w.tell = null;
      return result;
    }
    if (['plant', 'shoulder', 'lunge'].includes(w.tell)) {
      w.dash = Math.ceil((6 * 60) / (spec.speed * (k === 'Brute' ? 5 : 1)));
      w.pose = 'Run';
      w.tell = null;
      return result;
    }
    if (k === 'Clinger') w.grounded = true;
    return finish(visible && d < 1.7 && ray(w, p, solid, 1));
  }
  let tell = null;
  if (k === 'Sleeper' && !w.awake) {
    if (!p.moving || p.quiet || d > 4) return result;
    tell = 'rise';
  } else if (k === 'Clinger' && !w.grounded) {
    if (!visible || d > 1.5) return result;
    tell = 'grip';
  } else if (k === 'Breaker' && env.door?.closed && env.door.weak && dist(w, env.door) < 1.7) {
    tell = 'test';
    w.tests = 0;
  } else if (k === 'Listener' && w.heard) {
    tell = 'click';
    w.clicks = 1;
  } else if (k === 'BellCarrier' && !w.disabled && !w.rang && visible) tell = 'shake';
  else if (visible && d < 6 && ['Runner', 'Brute', 'Shadow'].includes(k)) tell = spec.tell;
  else if (visible && d < 1.38) tell = k === 'Wader' ? 'breach' : 'reach';
  if (tell) {
    w.tell = tell;
    w.windup = spec.ticks;
    w.pose = 'Attack';
    const target = tell === 'test' ? env.door : tell === 'click' ? w.goal : p;
    w.yaw = Math.atan2(target.x - w.x, target.z - w.z);
    return result;
  }
  result.target = visible ? p : w.memory ? w.goal : null;
  return result;
}
export function arena(actors, p, env = {}) {
  const solid = env.solid ?? open,
    occupied = bins(actors);
  let total = 0;
  for (const w of actors) {
    if (w.hp <= 0) continue;
    const { target, damage } = advance(w, p, actors, solid, env);
    total += damage;
    if (!target) continue;
    const q = env.route?.(w, target) ?? target;
    const d = dist(w, q);
    if (d < 0.2) {
      w.pose = 'Idle';
      continue;
    }
    w.yaw = Math.atan2(q.x - w.x, q.z - w.z);
    const step = (specs[w.kind].speed * mobility(w)) / 60;
    const x = w.x + Math.sin(w.yaw) * step,
      z = w.z + Math.cos(w.yaw) * step;
    if (!solid(x, z) && !occupied(w, x, z)) {
      w.x = x;
      w.z = z;
      w.pose = 'Walk';
    }
  }
  return total;
}

// Rebuild local walkable cells only for obstructed routes, staggered by actor.
const paths = new WeakMap();
export function waypoint(w, target, solid, tick, id) {
  if (ray(w, target, solid, 1)) return target;
  let route = paths.get(w);
  if (!route || tick % 60 === id % 60) {
    const x0 = Math.round(w.x) - 16,
      z0 = Math.round(w.z) - 16;
    const bake = floor(33, 33, (x, z) => solid(x + x0, z + z0));
    const x = Math.min(32, Math.max(0, Math.round(target.x) - x0));
    const z = Math.min(32, Math.max(0, Math.round(target.z) - z0));
    route = (bake(544, x + 33 * z, w.kind) ?? []).map((c) => ({ x: c.x + x0, z: c.z + z0 }));
    paths.set(w, route);
  }
  while (route.length && dist(w, route[0]) < 0.36) route.shift();
  if (!route.length || solid(route[0].x, route[0].z)) return w;
  return route[0];
}
