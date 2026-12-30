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
test("upgraded PBR ground maps, Phase 08 foliage cards, civil GLBs, and crossings are staged", async () => {
  for (const name of ["P8_Karst_Rocks.glb", "PROP_B_DeadSnag_R09_Bark.glb", "P9_Water_Systems.glb"]) {
    const fd = openSync(file(name), "r"),
      header = Buffer.alloc(12);
    readSync(fd, header);
    closeSync(fd);
    assert.equal(header.toString("ascii", 0, 4), "glTF", name);
    assert.equal(header.readUInt32LE(8), statSync(file(name)).size, name);
  }
  for (const tex of [
    "tex_limestone_color.jpg", "tex_limestone_normal.jpg",
    "tex_sand_color.jpg", "tex_forest_color.jpg", "tex_forest_normal.jpg", "tex_forest_roughness.jpg",
    "tex_moss_color.jpg", "tex_mud_color.jpg", "tex_apron_color.jpg",
    "tex_gravel_color.jpg", "tex_road_color.jpg", "tex_road_normal.jpg",
    "tex_concrete_color.jpg", "tex_concrete_normal.jpg",
  ]) {
    assert.equal(readFileSync(file(tex)).readUInt16BE(), 0xffd8, tex);
  }
  for (const png of [
    "grass_clump_dry.png", "grass_clump_meadow.png", "grass_clump_sedge.png",
    "fern_frond.png", "shrub_spray.png",
  ]) {
    const hdr = readFileSync(file(png));
    assert.equal(hdr.readUInt32BE(0), 0x89504e47, png);
  }
  assert.equal(world.separated_crossings.length, 6);
  const mainSrc = readFileSync("main.cjs", "utf8");
  assert.match(mainSrc, /png/, "main.cjs must allow .png foliage textures");
});
test("world_field.js matches height.bin exactly across all 12 districts with seamless boundaries", async () => {
  const { createWorldField } = await import("./world_field.js");
  const field = createWorldField(world);
  const heights = new Float32Array(readFileSync(file("height.bin")).buffer);
  let maxErr = 0;
  for (let z = 0; z <= 6000; z += 200) {
    for (let x = 0; x <= 8000; x += 200) {
      const ref = heights[(z / 10) * 801 + x / 10];
      const err = Math.abs(ref - field.baseElevation(x, z));
      if (err > maxErr) maxErr = err;
    }
  }
  assert.ok(maxErr < 0.001, `height parity error ${maxErr} m`);
  // Verify block boundaries are continuous
  for (const bx of [2000, 4000, 6000]) {
    for (let z = 0; z <= 6000; z += 500) {
      assert.ok(Math.abs(field.baseElevation(bx - 0.01, z) - field.baseElevation(bx + 0.01, z)) < 0.05);
    }
  }
  // Verify I1 road orientation matches layout (no flipped axes)
  assert.ok(field.sampleFull(978, 978).road > 0.5, "I1->I2 road must be masked");
  assert.ok(field.sampleFull(959, 927).road < 0.05, "I1 spawn south of clinic must be off-road");
});
