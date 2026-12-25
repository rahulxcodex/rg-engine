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

import { frames, floor } from "./route.mjs";
test("Clinic clearance, jambs and surface boundaries", () => {
  const n = new Navigation();
  frames(n);
  for (const z of [36, 46]) {
    assert(n.free(-41, z, 0.43));
    assert(!n.free(-40.1, z));
    assert.equal(
      n.trace({ x: -41, y: 1.62, z: z - 1 }, { x: 0, y: 0, z: 1 }, 2),
      2,
    );
  }
  assert.equal(floor({ x: -41, z: 37 }), "tile");
  assert.equal(floor({ x: -54, z: 28 }), "wet");
  assert.equal(floor({ x: -56, z: 28 }), "asphalt");
});

import { cueAt, pose } from "./motion.mjs";
import { Object3D } from "three";
test("AR-30 cues occur once per mark, the magazine clears and a swap restores the grip", () => {
  const parts = new Map();
  const rig = pose({
    getObjectByName(name) {
      const obj = new Object3D();
      parts.set(name, obj);
      return obj;
    },
  });
  const cues = [];
  for (let t = 0; t <= 87; t++) {
    if (cueAt(87 - t) >= 0) cues.push(t);
    rig(87 - t, 0);
    if (t === 42) assert(parts.get("Magazine").position.y < -0.2);
    if (t >= 67) assert.equal(parts.get("Magazine").position.length(), 0);
  }
  assert.deepEqual(cues, [0, 20, 42, 67, 87]);
  rig(45, 0);
  rig(0, 0);
  for (const name of ["Magazine", "Support"])
    assert.equal(parts.get(name).position.length(), 0);
});

test("Shots and grenades resolve the closest surface and outward normal", () => {
  const n = new Navigation();
  n.add(5, 0, 1, 6, 3);
  n.add(2, 0, 1, 6, 2, 0, "metal");
  const p = { x: 0, y: 1, z: 0 },
    v = { x: 1, y: 0, z: 0 };
  assert.deepEqual(n.contact(p, v, 9), {
    surface: "metal",
    normal: { x: -1, y: 0, z: 0 },
    point: { x: 1.5, y: 1, z: 0 },
    t: 1.5,
  });
  assert.equal(n.contact(p, v, 9, 0.125).t, 1.375);
  assert.equal(n.contact(p, v, 1), null);
  assert.equal(
    n.contact({ x: -54, y: 2, z: 28 }, { x: 0, y: -1, z: 0 }, 8).surface,
    "wet",
  );
  assert.equal(
    n.contact({ x: -41, y: 2, z: 41 }, { x: 0, y: -1, z: 0 }, 8).surface,
    "tile",
  );
});
