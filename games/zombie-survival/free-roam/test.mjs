import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, openSync, closeSync, readSync, statSync } from "node:fs";
const file = (name) => "app/" + name;
const world = JSON.parse(readFileSync(file("world.json")));
test("all districts and encounter actors are staged", () => {
  assert.equal(world.districts.length, 12);
  assert.equal(world.sites.length, 60);
  assert.equal(world.routes.length, 113);
  for (const [role, count] of Object.entries({
    anchors: 60,
    homes: 72,
    vehicles: 111,
    npc: 28,
    boss: 10,
    infected: 185,
    prop: 56,
    extra_structures: 1,
    wildlife: 8,
  })) {
    assert.equal(
      world.objects.filter((o) => o.role === role).length,
      count,
      role,
    );
  }
  const heights = new Float32Array(readFileSync(file("height.bin")).buffer);
  assert.equal(heights.length, 801 * 601);
  assert.ok(heights.every(Number.isFinite));
  const files = new Set([
    "rifle.glb",
    "pistol.glb",
    "P8_Tree_Birch.glb",
    "P8_Tree_ScotsPine_Hero.glb",
  ]);
  for (const o of world.objects) {
    assert.ok(o.x >= 0 && o.x <= 8000 && o.z >= 0 && o.z <= 6000, o.name);
    files.add(o.file);
  }
  for (const name of files) {
    assert.match(name, /^[\w.-]+\.glb$/);
    const fd = openSync(file(name), "r"),
      header = Buffer.alloc(12);
    readSync(fd, header);
    closeSync(fd);
    assert.equal(header.toString("ascii", 0, 4), "glTF", name);
    assert.equal(header.readUInt32LE(8), statSync(file(name)).size, name);
  }
  for (const name of ["shot.wav", "reload.wav", "growl.wav"])
    assert.equal(readFileSync(file(name)).toString("ascii", 0, 4), "RIFF");
  for (const name of ["forest.jpg", "road.jpg"])
    assert.equal(readFileSync(file(name)).readUInt16BE(), 0xffd8);
});
test("RG survival restores magazines, rejects corrupt snapshots and advances at 60 Hz", async () => {
  const {
    instance: { exports: r },
  } = await WebAssembly.instantiate(readFileSync(file("rg.wasm")));
  assert.ok(r.restore_roam(87, 10, 360, 22, 9, 55, 2, 0, 0, 0, 195));
  assert.equal(r.fire(), 1);
  assert.equal(r.ammo(), 21);
  assert.equal(r.fire(), 0);
  assert.equal(r.reload(), 1);
  for (let i = 0; i < 87; i++) r.step(true, false);
  assert.equal(r.ammo(), 30);
  assert.equal(r.bag(0), 46);
  assert.equal(r.stamina(), 273);
  assert.equal(r.restore_roam(1, 1, 1, 99, 0, 0, 0, 0, 0, 0, 0), 0);
  assert.equal(r.health(), 87);
  assert.equal(r.live(), 195);
  r.kill();
  assert.equal(r.live(), 194);
  r.select(2);
  assert.equal(r.ammo(), 9);
});
