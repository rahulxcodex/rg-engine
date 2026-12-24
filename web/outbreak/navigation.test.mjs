import test from "node:test";
import assert from "node:assert/strict";
import { Navigation, LIMIT } from "./navigation.mjs";

test("cover blocks shots at torso height but not shots through a window", () => {
  const n = new Navigation();
  n.add(2, 0, 1, 6, 1.1);
  n.add(2, 0, 1, 6, 5, 2.7);
  const ray = { x: 1, y: 0, z: 0 };
  assert.equal(n.trace({ x: 0, y: 0.8, z: 0 }, ray, 10), 1.5);
  assert.equal(n.trace({ x: 0, y: 1.5, z: 0 }, ray, 10), 10);
  assert.equal(n.trace({ x: 0, y: 3, z: 0 }, ray, 10), 1.5);
  assert.equal(n.free(2, 0), false);
  assert.equal(n.free(LIMIT, 0), false);
});
test("flow field reaches the player through an opening and excludes enclosed spawns", () => {
  const n = new Navigation();
  for (const s of [-1, 1]) {
    n.add(5 * s, 0, 0.5, 10, 4);
    n.add(0, 5 * s, 10, 0.5, 4);
  }
  n.add(0, 11, 14, 1, 3);
  n.bake();
  const goal = { x: 0, z: 8 };
  n.update(goal);
  assert(!n.reachable(0, 0));
  assert(n.reachable(0, 14));
  const p = { x: 0, z: 14 };
  for (let i = 0; i < 60 && (p.x !== goal.x || p.z !== goal.z); i++) {
    const aim = n.steer(p, goal);
    n.move(p, aim.x - p.x, aim.z - p.z);
  }
  assert.deepEqual(p, goal);
});
