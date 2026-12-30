import { computeBlastDamage } from './combat-p04.js';
import { clear, sound } from './encounter.js';

export const utilities = {
  IC05: 'Frag', IC06: 'Smoke', IC07: 'Stun', IC34: 'Tin decoy',
  IC52: 'Bottle', IC53: 'Chalk', IC54: 'Cold flare', IC55: 'Paint',
};

export function selectUtility(room, after) {
  const stock = JSON.parse(room.inv_view()).register.filter(row => utilities[row.ic_id] && row.carried > 0);
  return stock[(stock.findIndex(row => row.ic_id === after) + 1) % stock.length];
}

export function releaseItem(room, fight, p, id, solid, height) {
  if (!utilities[id] || fight.projectile || fight.reload) return 'Hands busy';
  const dx = Math.sin(p.yaw), dz = Math.cos(p.yaw);
  for (let i = 1; i <= 6; i++)
    if (solid(p.x + dx*i/10, p.z + dz*i/10)) return 'Throw blocked';
  const result = room.inv_action('throw:' + id);
  if (result !== 'Throw ' + id + ': Consumed') return result;
  const angle = Math.max(-1, Math.min(1.2, p.pitch + 0.22));
  const speed = 13 * Math.cos(angle);
  fight.projectile = { id, x:p.x, z:p.z, y:height, vx:dx*speed, vz:dz*speed,
    vy:13*Math.sin(angle), age:0 };
  return utilities[id] + ' thrown';
}

// Advance once per field tick. Keep flight and active effects in the encounter save.
export function stepItems(fight, solid, floor) {
  const effects = fight.utilities ??= [];
  for (let i = effects.length - 1; i >= 0; i--) {
    const e = effects[i];
    if (--e.life <= 0) effects.splice(i, 1);
  }
  const q = fight.projectile;
  if (!q) return;
  const {id} = q;
  q.age++;
  for (let i = 0; i < 4 && !q.rest; i++) {
    const x = q.x + q.vx/240, z = q.z + q.vz/240;
    if (solid(x,z)) {
      q.vx = q.vz = 0;
      q.hit = true;
    } else {
      q.x = x;
      q.z = z;
    }
    q.vy -= 9.81/240;
    q.y += q.vy/240;
    const ground = floor(q.x,q.z) + 0.07;
    if (q.y <= ground) {
      q.y = ground;
      q.rest = true;
    }
  }
  const grenade = ['IC05','IC06','IC07'].includes(id);
  if (q.age < (grenade ? 78 : 240) && (grenade || !(q.hit || q.rest))) return;
  delete fight.projectile;
  const life = { IC06:510, IC54:900, IC53:1800, IC55:1800 }[id] ?? 24;
  effects.push({ id, x:q.x, y:q.y, z:q.z, life });
  if (effects.length > 24) effects.shift();
  const radius = {IC05:48, IC07:32, IC34:38, IC52:22}[id];
  if (radius) sound(fight,q,radius,solid);
  if (id === 'IC05' || id === 'IC07') {
    for (const w of fight.walkers) {
      const d = Math.hypot(w.x-q.x,w.z-q.z,floor(w.x,w.z)+1-q.y);
      if (!w.hp || d >= 8 || !clear(q,w,solid)) continue;
      if (id === 'IC05') w.hp = Math.max(0,w.hp-Math.round(computeBlastDamage(120,8,d,'open')));
      w.stun = Math.max(w.stun,id === 'IC07' ? 180 : 30);
      w.windup = 0;
    }
  }
  return id;
}
