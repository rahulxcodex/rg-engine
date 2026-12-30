import assert from "node:assert/strict";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import * as T from "three";
import { buildSettlements } from "../settlement.js";
import { createWorldField } from "../world_field.js";

test("each cottage and shed has a reversible, unobstructed entrance", () => {
  const world = JSON.parse(readFileSync("app/world.json"));
  const scene = new T.Scene();
  const field = createWorldField(world);
  const village = buildSettlements(scene, world, field, {});
  const panels = scene.children[0].children[2];
  assert.equal(panels.count, village.houseCount + village.shedCount);
  console.log(village.houseCount, "cottages,", village.shedCount, "sheds");
  assert.ok(panels.count > world.sites.length * 3);
  const m = new T.Matrix4();
  for (let i = 0; i < panels.count; i++) {
    panels.getMatrixAt(i, m);
    const center = new T.Vector3().setFromMatrixPosition(m);
    const front = new T.Vector3(0,0,1).transformDirection(m);
    const at = t => center.clone().addScaledVector(front,t);
    const outside = at(1);
    const p = { x: outside.x, z: -outside.z };
    const ray = new T.Ray(outside, front.clone().negate());
    assert.ok(village.blocked(center.x,-center.z));
    assert.ok(village.shotDistance(ray,2) < 2);
    assert.ok(village.nearest(p).toggle());
    assert.equal(village.shotDistance(ray,2), 2);
    for (let j = 10; j >= -10; j--) {
      const v = at(j/10);
      assert.equal(village.blocked(v.x,-v.z), false, 'entrance '+i);
    }
    assert.equal(village.nearest({x:center.x,z:-center.z}).toggle(),false);
    const inside = at(-1);
    assert.ok(Number.isFinite(village.floorAt(inside.x,-inside.z)));
    assert.ok(village.nearest({x:inside.x,z:-inside.z}).toggle());
    assert.ok(village.blocked(center.x,-center.z));
  }
});

import { actors } from "../actors.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { buildStructures } from "../structures.js";

test("rendered crossing tops support traversal and preserve lower routes", () => {
  const world = JSON.parse(readFileSync("app/world.json"));
  const field = createWorldField(world);
  const civil = buildStructures(new T.Scene(), world, field, {});
  for (const {east_m:x, north_m:z, clearance_m:h} of world.separated_crossings) {
    const base = field.height(x,z);
    assert.equal(civil.surfaceHeight(x,z,base,base), base);
    assert.equal(civil.surfaceHeight(x,z,base+h,base), base+h+0.275);
  }
});

test("collision and controls use staged clinic and hatchback geometry", async t => {
  // Parse real GLB geometry in Node without a display. Skip image decoding only.
  globalThis.self = globalThis;
  globalThis.createImageBitmap = async () => ({width:1,height:1});
  globalThis.document = {createElement: () => ({getContext: () => ({
    createRadialGradient: () => ({addColorStop(){}}), fillRect(){},
  })})};
  t.mock.method(GLTFLoader.prototype, "loadAsync", async function(file) {
    if (file === "steps") {
      const scene = new T.Group();
      for (let i=0; i<10; i++) {
        const tread = new T.Mesh(new T.BoxGeometry(2,0.28,0.36));
        tread.position.set(0,0.14+0.28*i,1.62-0.36*i);
        scene.add(tread);
      }
      return {scene};
    }
    const bytes = readFileSync("app/"+file);
    return this.parseAsync(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.length),"");
  });
  const objects = [
    {x:100,z:100,name:"I1",role:"anchors",file:"ART09_I1_WestRoad_Clinic.glb"},
    {x:150,z:100,name:"Hatchback",role:"vehicles",file:"p6_art10_west_road_hatchback.glb"},
    {x:200,z:100,name:"Stairs",role:"homes",file:"steps"},
  ];
  const ground = {height:()=>0, normalAt:()=>[0,1,0], blocked:()=>false};
  const pop = actors(new T.Scene(),{objects},ground,()=>{});
  const p = {x:100,z:92,y:0};
  pop.update(p);
  await pop.ready();
  assert.ok(objects.every(o=>o.root));
  const [clinic,car] = objects;
  const door = clinic.doorRecs.find(d=>d.name==="Door_South_L");
  const hinge = door.pivot.getWorldPosition(new T.Vector3());
  p.x = hinge.x+0.98;
  p.z = -hinge.z-1;
  assert.equal(pop.findNearestInteractable(p).kind,"door");
  assert.ok(pop.blocked(p.x,-hinge.z-0.3,0,0.07,0));
  pop.interact(p);
  pop.frame(1,p);
  clinic.root.updateMatrixWorld(true);
  for(let i=0;i<30;i++){
    assert.ok(!pop.blocked(p.x,p.z,0,0.07,p.y),"clinic blocked at "+p.z);
    p.z+=0.07;
    p.y=pop.walkHeight(p.x,p.z,p.y);
  }
  pop.interact(p);
  assert.equal(door.open,false);
  Object.assign(p,{x:150,z:98,y:0});
  pop.interact(p);
  assert.ok(pop.isDriving());
  const keys = new Set(["KeyW"]);
  for(let i=0;i<60;i++) pop.updateDriving(1/60,keys,p);
  assert.ok(p.z>105);
  const plate = car.root.getObjectByName("ART10_Plate_Front");
  assert.ok(-plate.getWorldPosition(new T.Vector3()).z > p.z);
  const spawn = pop.exitPosition(p);
  assert.ok(pop.isDriving());
  pop.interact(p);
  assert.equal(pop.isDriving(),false);
  assert.deepEqual({x:p.x,z:p.z},spawn);
  assert.ok(Math.hypot(car.x-p.x,car.z-p.z)>2);
  let y=0;
  for(let i=0;i<54;i++){
    const z = 98+i*0.07;
    assert.equal(pop.blocked(200,z,0,0.07,y),false);
    y += (pop.walkHeight(200,z+0.07,y)-y)*0.35;
  }
  assert.ok(y>2.65);
});
