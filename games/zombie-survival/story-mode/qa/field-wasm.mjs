// Run after build.sh to test the actual campaign bindings and generated map.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as T from 'three';
import {Clinic, initSync} from '../pkg/second_bell.js';
import {landscape} from '../valley.js';
import {populateCampaign} from '../neighborhood.js';

initSync({module:readFileSync(new URL('../pkg/second_bell_bg.wasm',import.meta.url))});
let room=Clinic.new_story();
const step=(command=0)=>JSON.parse(room.field_tick(JSON.stringify({command})));
assert.equal(step(2).power,-1);
assert.equal(step(4).rounds,29);
assert.equal(step(4).fired,false);
const bytes=room.save();
room.free();
room=Clinic.load(bytes);
assert.equal(step().rounds,29);
for(let t=0;t<10;t++) step();
assert.ok(step(5).reload);
for(let t=0;t<90;t++) step();
assert.equal(step().reserve,89);
assert.equal(step().rounds,30);
const world=landscape(JSON.parse(room.valley_scene()));
room.free();
const scene=new T.Scene();
populateCampaign(T,scene,world);
assert.equal(world.sites.length,132);
const neighborhood=world.neighborhood;
const panels=scene.getObjectByName('SettlementInfill').children[2];
assert.equal(panels.count,neighborhood.houseCount+neighborhood.shedCount);
const matrix=new T.Matrix4();
const failures=[];
for(let i=0;i<panels.count;i++){
  panels.getMatrixAt(i,matrix);
  const pos=new T.Vector3().setFromMatrixPosition(matrix);
  const forward=new T.Vector3(0,0,1).transformDirection(matrix);
  const p={x:pos.x+forward.x,z:-pos.z-forward.z};
  assert.ok(world.blocked(pos.x,-pos.z));
  assert.ok(neighborhood.nearest(p).toggle());
  for(let j=-10;j<=10;j++) {
    if(world.blocked(pos.x+forward.x*j/10,-pos.z-forward.z*j/10,0.22)) {
      failures.push(i);
      break;
    }
  }
}
assert.deepEqual(failures,[]);
const open=neighborhood.openPanels();
neighborhood.restorePanels([]);
assert.deepEqual(neighborhood.openPanels(),[]);
neighborhood.restorePanels(open);
assert.equal(neighborhood.openPanels().length,panels.count);
for(const door of world.doors){
  assert.ok(!world.blocked(door.x,door.z,0.22),'blocked doorway '+JSON.stringify(door));
  door.open=false;
  assert.ok(world.blocked(door.x,door.z,0.22));
  door.open=true;
}
console.log('Campaign inventory and reload passed.', world.doors.length,'authored entrances,',panels.count,'infill entrances,',world.trees.length,'tree and rock placements.');
