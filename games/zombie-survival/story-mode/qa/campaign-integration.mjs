import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';
import {Clinic,initSync} from '../pkg/second_bell.js';
import {landscape} from '../valley.js';
import {districtWave} from '../campaign-encounters.js';
import {encounter,restoreEncounter,tick} from '../encounter.js';
import {DISTRICT_DIRECTORS} from '../encounter-director.js';
import {populateCampaign} from '../neighborhood.js';
import * as T from 'three';

const path=name=>new URL('../pkg/'+name,import.meta.url);
initSync({module:readFileSync(path('second_bell_bg.wasm'))});
const layout=JSON.parse(readFileSync(path('campaign.json')));
const room=Clinic.new_story();
const world=landscape(JSON.parse(room.valley_scene()),layout);
populateCampaign(T,new T.Scene(),world);
for(const r of [...layout.routes,...layout.cross_district_edges]){
  const segments=world.lanes.filter(l=>l.id===r.id);
  assert.ok(segments.length,r.id);
  for(const s of segments) assert.ok(s.len>0 && Number.isFinite(s.rise(.5)),r.id);
}
for(const c of layout.separated_crossings){
  const heights=world.lanes.filter(l=>l.id===c.upper_route_id).map(l=>{
    const t=Math.max(0,Math.min(1,((c.east_m-l.x)*l.dx+(c.north_m-l.z)*l.dz)/(l.len*l.len)));
    return {d:Math.hypot(c.east_m-l.x-l.dx*t,c.north_m-l.z-l.dz*t),h:l.rise(t)};
  }).sort((a,b)=>a.d-b.d);
  assert.ok(Math.abs(heights[0].h-c.clearance_m)<.01,c.id);
}
for(const s of [...world.scenery,...layout.homes,...layout.anchors]){
  const model=s.model??(s.name?.startsWith('districts/')?s.name:null);
  if(model)assert.ok(existsSync(path(model+'.glb')),model);
}
// A home and an arena may have the same ID, but must never share a mesh.
for (let i = 1; i <= 10; i++) {
  const id = 'B' + String(i).padStart(2, '0');
  const file = 'districts/boss_' + id;
  assert.ok(!layout.homes.some(home => home.model === file));
  const bytes = readFileSync(path(file + '.glb'));
  const doc = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)));
  assert.ok(doc.skins?.length, id);
  for (const clip of ['Idle', 'Telegraph'])
    assert.ok(doc.animations.some(a => a.name.includes(id) && a.name.endsWith('_' + clip)), id + clip);
}
const solid=(x,z)=>world.blocked(x,z,0.4);
const waves=layout.encounters.filter(e=>!/^M0[12]/.test(e.beat));
for(const e of [...waves,...DISTRICT_DIRECTORS]){
  const site=world.byId.get(e.site??e.anchor);
  const p={x:site.x,z:site.z-16};
  const id=e.beat??e.id;
  const state={mission:40,beat:3};
  const fight=encounter();
  fight.clearedWaves=[...waves,...DISTRICT_DIRECTORS].map(w=>w.beat??w.id).filter(key=>key!==id);
  districtWave(fight,state,p,world,solid);
  assert.equal(fight.wave?.id,id);
  assert.equal(fight.walkers.length,e.maxActive??e.units.reduce((n,[,count])=>n+count,0),id);
  for(const w of fight.walkers)assert.ok(!solid(w.x,w.z),id);
  for(let i=0;i<6;i++)tick(fight,p,world,solid,-1,true);
  assert.ok(room.save_encounter(JSON.stringify(fight)));
  const saved=Clinic.load(room.save());
  const restored=restoreEncounter(JSON.parse(saved.travel_state()).travel.opening.encounter);
  saved.free();
  assert.equal(restored.wave?.id,id);
  restored.walkers.forEach(w=>w.hp=0);
  districtWave(restored,state,p,world,solid);
  assert.ok(restored.clearedWaves.includes(id));
  assert.equal(restored.walkers.length,0);
}
room.free();
console.log(waves.length,'layout waves and',DISTRICT_DIRECTORS.length,'directors passed spawning, simulation, save/load and clearance');
