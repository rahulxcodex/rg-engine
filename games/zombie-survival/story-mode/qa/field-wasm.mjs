import {beginUse, advanceUse} from '../supplies.js';
import {selectUtility,releaseItem} from '../field-items.js';
import {encounter} from '../encounter.js';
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
assert.equal(step(6).weapon_id,'IC12');
for(let t=0;t<20;t++) step();
assert.equal(step(4).rounds,14);
for(let t=0;t<20;t++) step();
assert.equal(step(6).rounds,30);
for(let t=0;t<20;t++) step();
assert.equal(selectUtility(room).carried,2);
assert.equal(releaseItem(room,encounter(),{x:0,z:0,pitch:0,yaw:0},'IC05',()=>false,1.6),'Frag thrown');
assert.equal(selectUtility(room).carried,1);
const patient = {hp:75}, stamina = {value:15}, local = {};
for (const key of ['KeyU','KeyI','KeyO']) {
  beginUse(key,local,0,patient,stamina,room);
  advanceUse(local,58,patient,stamina,room,true);
}
assert.deepEqual(patient,{hp:100,armor:25});
assert.equal(stamina.value,100);
assert.deepEqual(JSON.parse(room.inv_view()).register
  .filter(row=>['IC02','IC03','IC04'].includes(row.ic_id)).map(row=>row.carried),[1,0,0]);
const world=landscape(JSON.parse(room.valley_scene()),JSON.parse(readFileSync(new URL('../pkg/campaign.json',import.meta.url))));
room.free();
const scene=new T.Scene();
populateCampaign(T,scene,world);
assert.equal(world.sites.length,132);
const neighborhood=world.neighborhood;
assert.equal(neighborhood.doorCount,neighborhood.houseCount+neighborhood.shedCount);
const failures=[];
for(let i=0;i<neighborhood.doorCount;i++){
  const matrix=neighborhood.getDoorMatrix(i);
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
assert.equal(neighborhood.openPanels().length,neighborhood.doorCount);
assert.ok(world.doors.some(d=>d.gate));
for(const door of world.doors){
  assert.ok(!world.blocked(door.x,door.z,0.22),'blocked doorway '+JSON.stringify(door));
  door.open=false;
  assert.ok(world.blocked(door.x,door.z,0.22));
  door.open=true;
}
console.log('Campaign inventory and reload passed.', world.doors.length,'authored entrances,',neighborhood.doorCount,'infill entrances,',neighborhood.cellCount,'240m cells,',world.trees.length,'tree and rock placements.');

// Exercise the real field bindings after collecting fragments at their sites.
// Use an independent checkpoint for each power to isolate charge and cooldown.
room=Clinic.start();
const data=JSON.parse(room.valley_scene());
for(const f of data.fragments.slice(1,4)){
  const snapshot=JSON.parse(new TextDecoder().decode(room.save()));
  const site=data.sites.find(s=>s.id===f.anchor);
  snapshot.valley.travel.player={x:site.x,z:site.z-12,yaw:0};
  room.free();
  room=Clinic.load(new TextEncoder().encode(JSON.stringify(snapshot)));
  room.inspect_site(f.id);
}
const unlocked=room.save();
room.free();
for(const [id,ticks] of [[1,6],[2,12],[3,18]]){
  room=Clinic.load(unlocked);
  const tick=(command=0,extra={})=>JSON.parse(room.field_tick(JSON.stringify({
    command,car:[20,4,1],walkers:[[7,2,1],[8,2,-1]],...extra
  })));
  assert.equal(tick(id).winding,id);
  for(let i=1;i<ticks;i++) assert.equal(tick().power,0);
  const result=tick();
  assert.equal(result.power,id);
  assert.ok(result.wait[id-1]>0);
  if(id===1){
    assert.deepEqual(result.targets,[20]);
    assert.equal(result.noise,18);
  } else if(id===2){
    assert.ok(result.hush>0);
    assert.equal(tick(0,{sprint:true}).hush,0);
  } else {
    assert.deepEqual(result.targets,[7]);
    assert.equal(result.stun,60);
  }
  room.free();
}
console.log('Knock, Hush and Recoil passed after discovery and save/load.');
