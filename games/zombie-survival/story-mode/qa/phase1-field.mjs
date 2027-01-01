// Checkpoint fixtures isolate binding, collision and persistence checks from travel time.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as T from 'three';
import { Clinic, initSync } from '../pkg/second_bell.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';
import { follow } from '../people-p06.js';
import { advanceCart, escortResidents, targetFor, availableJobs, escortReady } from '../phase1-field.js';
import { clear, encounter, restoreEncounter } from '../encounter.js';

const read = name => readFileSync(new URL('../'+name, import.meta.url));
initSync({module:read('pkg/second_bell_bg.wasm')});
const stops = JSON.parse(read('opening.json'));
const jobs = JSON.parse(read('phase1-jobs.json'));
const layout = JSON.parse(read('pkg/campaign.json'));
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
assert.ok(!escortReady({},stops[8]));
assert.ok(escortReady({escort:stops[8]},stops[8]));
const solid = (x,z) => world.blocked(x,z,0.22);
const stop = id => stops.find(q=>q.id===id);
let fight=encounter();
fight.walkers.forEach(w=>w.hp=0);
for (let i=0;i<2000;i++) {
  fight.ticks++;
  follow(fight,8,{x:986,z:993},stop('pad'),world,solid);
}
assert.ok(escortReady(fight,stop('pad')),JSON.stringify(fight.escort));
for (let i=0;i<200;i++) {
  const p={x:2350+i*0.04,z:1175};
  assert.ok(!solid(p.x,p.z),'Blocked trolley lane');
  advanceCart(fight,p,stop('cart'),stop('bridge'));
  if (i===100) fight=restoreEncounter(structuredClone(fight));
}
assert.equal(fight.cartX,stop('bridge').x);
for(let i=0;i<500;i++) {
  fight.ticks++;
  escortResidents(fight,stop('residents'),stop('hinge'),world,solid);
  if (i===90) fight=restoreEncounter(structuredClone(fight));
}
for(const r of fight.residents) assert.ok(Math.hypot(r.x-3713,r.z-871)<4,JSON.stringify(r));
for (const alt of [false,true]) {
  room=Clinic.new_story();
  assert.equal(room.phase1_job('S01-0',false),false);
  room.finish_dispatch();
  while (state().mission < 5) {
    const before=state();
    const q=targetFor(stops,jobs,before.travel.opening,{});
    const useAlt=alt && !!q.alt && q.id!=='band';
    const location=useAlt && q.pharmacy || alt && q.copy || q;
    approach({...q,...location});
    assert.equal(room.confirm_beat('A'),false);
    assert.equal(room.opening_action('unknown',false,false),false);
    assert.ok(room.opening_action(q.id,useAlt,alt),q.id);
    assert.equal(room.opening_action(q.id,useAlt,alt),false);
    const after=state();
    restore();
    assert.deepEqual(state(),after,q.id);
    if(q.id==='badge') assert.deepEqual(availableJobs(jobs,state()),[0]);
    if(q.id==='power') assert.equal(state().choices.Power,alt?'B':'A');
  }
  assert.equal(state().mission,5);
  assert.equal(state().choices.Power,alt?'B':'A');
  assert.ok(Math.hypot(state().travel.player.x-480,state().travel.player.z-1530)<18);
  for (const item of ['Pocket receiver','Two-channel patch lead','Ration ledger','Field cooking','Workshop key'])
    assert.equal(state().travel.opening.inventory.filter(i=>i===item).length,1);
  for (const [i,job] of jobs.entries()) {
    for (const task of job.tasks) {
      approach(task);
      if(task.offer) assert.ok(room.phase1_job(task.id,true));
      assert.ok(room.phase1_job(task.id,alt && !!task.end),task.id);
      assert.equal(room.phase1_job(task.id,false),false);
      restore();
    }
    assert.equal(state().side[i+1],alt?'ChoiceB':'ChoiceA');
  }
  assert.deepEqual(state().favor,{Clinic:2,Rail:2});
  assert.deepEqual(availableJobs(jobs,state()),[]);
  room.free();
}
console.log('Phase 1 field host passed both routes, I3 reloads and eight side outcomes');

// A legacy journal that completed M03A still starts at the first M03B field task.
room = Clinic.start();
for (const id of ['cart','bridge']) {
  approach(stop(id));
  assert.ok(room.opening_action(id,false,false));
}
const legacy = JSON.parse(new TextDecoder().decode(room.save()));
room.free();
delete legacy.valley.travel.opening.jobs;
legacy.valley.travel.opening.step = 20;
room = Clinic.load(new TextEncoder().encode(JSON.stringify(legacy)));
assert.equal(stops[state().travel.opening.step].id,'book');
assert.deepEqual(state().travel.opening.jobs,[0,0,0,0,0,0,0,0]);
room.free();
