// Checkpoint fixtures isolate binding, collision and persistence checks from travel time.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as T from 'three';
import { Clinic, initSync } from '../pkg/second_bell.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';

import { targetFor, availableJobs } from '../phase1-field.js';
import { clear } from '../encounter.js';

const read = name => readFileSync(new URL('../'+name, import.meta.url));
initSync({module:read('pkg/second_bell_bg.wasm')});
const stops = JSON.parse(read('opening.json'));
const jobs = JSON.parse(read('phase1-jobs.json'));
const layout = JSON.parse(read('data/karst_valley_layout.json'));
let room = Clinic.new_story();
const world = landscape(JSON.parse(room.valley_scene()),layout);
populateCampaign(T,new T.Scene(),world);
room.free();
const state = () => JSON.parse(room.travel_state());
function restore(location) {
  const snap = JSON.parse(new TextDecoder().decode(room.save()));
  if (location) snap.valley.travel.player = { x:location.x,z:location.z,yaw:0 };
  room.free();
  room = Clinic.load(new TextEncoder().encode(JSON.stringify(snap)));
}
function approach(q) {
  const solid = (x,z) => world.blocked(x,z,0.24);
  for (let i=0;i<24;i++) {
    const p={x:q.x+1.25*Math.cos(i*Math.PI/12),z:q.z+1.25*Math.sin(i*Math.PI/12)};
    if (!solid(p.x,p.z) && clear(p,q,solid)) return restore(p);
  }
  assert.fail('Blocked approach '+q.id+' at '+q.x+','+q.z);
}
for (const phase of [2,3]) {
  stops.push(...JSON.parse(read('data/phase'+phase+'/route.json')));
  jobs.push(...JSON.parse(read('data/phase'+phase+'/jobs.json')));
}
for (const help of ['none','A','B','late']) {
  room=Clinic.new_story();
  room.finish_dispatch();
  const alt=help==='B';
  function finishJobs() {
    for(const i of availableJobs(jobs,state())) {
      if (i<4) continue;
      for(const q of jobs[i].tasks) {
        approach(q);
        if(q.offer) assert.ok(room.phase1_job(q.id,true));
        assert.ok(room.phase1_job(q.id,alt && !!q.alt),q.id);
        restore();
        assert.equal(room.phase1_job(q.id,false),false);
      }
    }
  }
  while(state().mission<=12) {
    const before=state();
    const q=targetFor(stops,jobs,before.travel.opening,{});
    const other=alt && !!q.alt && q.id!=='band';
    approach({...q,...(other && (q.via??q.pharmacy))});
    assert.equal(room.confirm_beat('A'),false);
    assert.ok(room.opening_action(q.id,other,false),q.id);
    assert.equal(room.opening_action(q.id,other,false),false);
    if (q.id==='racks') {
      assert.equal(room.field_transfer('I2',true),false);
      assert.ok(room.field_transfer('J1',false));
      assert.ok(room.field_transfer('K2',false));
    }
    if (q.id==='roof') {
      assert.ok(room.field_transfer('L1',false));
      assert.ok(room.field_transfer('L2',false));
    }
    if (q.id==='bilge') {
      restore({x:7390,z:590});
      assert.ok(room.recover_crossing());
      assert.equal(state().travel.player.z,578);
      assert.ok(state().travel.opening.inventory.includes('Sealed transfer book'));
    }
    if (q.id==='span') assert.equal(state().travel.player.x,6580);
    const after=state();
    restore();
    assert.deepEqual(state(),after);
    if(before.mission!==after.mission && ['A','B'].includes(help)) finishJobs();
    if(after.mission===9) assert.equal(after.storm,'Rising');
  }
  assert.equal(state().mission,13);
  if(help==='late') finishJobs();
  if(help==='none') assert.ok(!state().side[7]);
  if(help==='A') assert.deepEqual(state().certificates,['Brake','Witness']);
  if(help==='B') assert.equal(state().side[7],'ChoiceB');
  if(help==='late') {
    assert.deepEqual(state().side[7],{LateTurnIn:'A'});
    assert.equal(state().side[8],'ChoiceA');
  }
  assert.deepEqual(state().fragments,alt?[1]:[1,2,3]);
  for(const item of ['Pipe striker','Rail shuttle','Switch key','Freight travel','Fixed moorings','Line launcher','Stamped truck lamp','Cold flare belt'])
    assert.ok(state().travel.opening.inventory.includes(item),item);
  room.free();
}
console.log('M05–M12 field routes and checkpoint handoffs passed');
