import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { weaponMotion } from '../field-motion.js';
import { axles, bindWheels, parkVehicle } from '../fleet.js';
import { foliageGeometry, attachWorldP02 } from '../world-p02.js';

test('weapon kick rises, settles and recovers identically across skipped frames', () => {
  const p = {yaw:0,pitch:0,speed:0};
  function sample(id,ads,steps) {
    const update = weaponMotion();
    const first = update(p,1,id,true,ads);
    const peak = update(p,2,id,false,ads);
    let end;
    for (const step of steps) end = update(p,step,id,false,ads);
    return {first,peak,end};
  }
  const rifle = sample('IC10',0,[16]);
  assert.ok(rifle.peak.angle > rifle.first.angle);
  assert.ok(rifle.peak.angle > sample('IC10',1,[16]).peak.angle);
  assert.ok(rifle.peak.angle < sample('IC11',0,[16]).peak.angle);
  assert.ok(Math.abs(rifle.end.angle) < .003);
  assert.ok(Math.abs(rifle.end.angle - sample('IC10',0,Array(16).fill(1)).end.angle)<1e-10);
});

test('vehicle nose follows the road grade and wheel travel preserves static chassis', () => {
  const car = new T.Group();
  parkVehicle(car,{x:0,z:0,yaw:Math.PI/2},axles[1],x=>x*.18,2);
  const nose = new T.Vector3(0,0,1).applyQuaternion(car.quaternion);
  assert.ok(Math.abs(nose.y/nose.x-.18)<1e-6);
  assert.ok(Math.abs(car.position.y-2.006)<1e-6);
  const geo = new T.BufferGeometry();
  const pos = new T.Float32BufferAttribute([.88,0,1.62, 0,1,0],3);
  geo.setAttribute('position',pos);
  geo.setAttribute('normal',new T.Float32BufferAttribute([0,-1,0,0,1,0],3));
  car.add(new T.Mesh(geo,new T.MeshStandardMaterial({name:'MAT_FleetTire'})));
  const roll = bindWheels(car,1);
  roll(.00036*Math.PI/2);
  assert.ok(Math.abs(pos.getZ(0)-1.26)<1e-5);
  assert.equal(pos.getY(1),1);
  roll(0);
  assert.ok(Math.abs(pos.getY(0))<1e-5);
});

test('meadows return to the same roots after streaming and exclude road and water', () => {
  const world = {ground:()=>0,sites:[],trees:[],byId:new Map(),walls:[],
    onRoad:x=>x<0,water:{depth:(_x,z)=>z<0?1:0}};
  for (const low of [true,false]) {
    const scene = new T.Scene();
    const layer = attachWorldP02(scene,world,{},low);
    const grass = scene.children[0].children[0];
    const draw = x => {
      layer.update({x,z:0},1.6,{},1);
      return grass.instanceMatrix.array.slice(0,grass.count*16);
    };
    const first = draw(0);
    assert.ok(first.length > 0);
    for (let i=0;i<first.length;i+=16) assert.ok(first[i+12]>=0 && first[i+14]<=0);
    draw(100);
    assert.deepEqual(draw(0),first);
    assert.ok(foliageGeometry(true,low).index.count > 100);
  }
});
