// Ten minutes at 60 Hz. Feed 50 actors through a one-metre gate in a single file.
import { spawn, arena, hear } from '../infected-p05.js';
import assert from 'node:assert/strict';
const actors = Array.from({ length: 50 }, (_, id) => spawn('Walker', id, 0, -1 - id * 0.8));
const solid = (x, z) => Math.abs(z) < 0.3 && Math.abs(x) > 0.5;
const times = [];
for (let t = 0; t < 36000; t++) {
  const p = { x: 0, z: 50 + Math.sin(t / 600) * 8, smoke: true };
  const start = performance.now();
  if (t % 120 === 0) hear(actors, p, 120, solid);
  arena(actors, p, { solid });
  times.push(performance.now() - start);
  if (t === 6000) assert.ok(actors.every((w) => w.z > 0));
}
times.sort((a, b) => a - b);
console.log({
  ticks: times.length,
  medianMs: times[18000],
  p99Ms: times[35640],
  cleared: actors.filter((w) => w.z > 0).length,
});
