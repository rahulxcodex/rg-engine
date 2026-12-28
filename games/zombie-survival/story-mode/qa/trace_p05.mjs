import { arena, spawn, specs, hear, waypoint, sees } from '../infected-p05.js';
import assert from 'node:assert/strict';
const kinds = Object.keys(specs);
for (const group of [...kinds.map((k) => [k]), kinds]) {
  for (const cover of [false, true]) {
    const actors = group.map((k, id) => spawn(k, id, group.length === 1 ? 0 : id - 5, -1, 26));
    const p = { x: 0, z: 0.2, moving: true, deep: true };
    const door = { closed: cover, x: 0, z: 0, weak: true };
    const solid = (x, z) => door.closed && Math.abs(z) < 0.14 && Math.abs(x) < 2;
    hear(actors, p, 18, solid);
    for (let tick = 0; tick < 360; tick++) {
      const route = (w, q) => waypoint(w, q, solid, tick, w.id);
      const dealt = arena(actors, p, { door, solid, route });
      for (const w of actors) {
        assert.ok(Number.isFinite(w.x + w.z));
        if (tick % 30 === 0 || w.windup === 1 || dealt)
          console.log(
            JSON.stringify({
              tick,
              cover,
              mixed: group.length > 1,
              kind: w.kind,
              visible: sees(w, p, solid),
              target: w.goal,
              path: [w.x, w.z],
              tell: w.tell,
              contact: w.last,
              cooldown: w.stun,
              pose: w.pose,
            }),
          );
      }
    }
  }
}
