import assert from 'node:assert/strict';
import test from 'node:test';
import * as T from 'three';
import { encounter, restoreEncounter } from '../encounter.js';
import { selectUtility, releaseItem, stepItems, utilities } from '../field-items.js';
import { entrances, utilityEffects } from '../field-render.js';
import { WEAPON_PROFILES, resolveWeaponProfile } from '../weapon-profiles.js';

const free = () => false, ground = () => 0;
const p = {x:0,z:0,yaw:0,pitch:0};
test('campaign IDs and save IDs resolve to twelve distinct weapon models',()=>{
  const profiles = Object.values(WEAPON_PROFILES);
  assert.equal(new Set(profiles.map(w=>w.model)).size,12);
  for (const profile of profiles) {
    assert.equal(resolveWeaponProfile(profile.rustId),profile);
    assert.equal(resolveWeaponProfile(profile.icId),profile);
  }
});
test('selection skips empty stacks, reload and near walls never spend stock',()=>{
  const room = {inv_view:()=>JSON.stringify({register:[{ic_id:'IC05',carried:0},{ic_id:'IC06',carried:1}]})};
  assert.equal(selectUtility(room).ic_id,'IC06');
  const fight = encounter();
  assert.match(releaseItem(room,fight,p,'IC06',()=>true,1.5),/blocked/);
  fight.reload = 2;
  assert.match(releaseItem(room,fight,p,'IC06',free,1.5),/busy/);
});
for (const id of Object.keys(utilities)) test(id+' spends once, resumes in flight and expires',()=>{
  let spent = 0;
  const room = { inv_action:cmd=>{
    assert.equal(cmd,'throw:'+id);
    spent++;
    return 'Throw '+id+': Consumed';
  }};
  const fight = encounter();
  releaseItem(room,fight,p,id,free,1.5);
  releaseItem(room,fight,p,id,free,1.5);
  assert.equal(spent,1);
  const scene = new T.Scene();
  const render = utilityEffects(scene);
  render(fight);
  const wall = (_,z)=>z>=4;
  for(let i=0;i<6;i++) stepItems(fight,wall,ground);
  const copy = restoreEncounter(JSON.parse(JSON.stringify(fight)));
  assert.ok(copy.projectile);
  for (let i=6;i<78;i++) {
    stepItems(fight,wall,ground);
    stepItems(copy,wall,ground);
  }
  assert.deepEqual(copy,fight);
  assert.equal(fight.projectile,undefined);
  if (['IC05','IC06','IC07'].includes(id)) assert.equal(fight.utilities[0].id,id);
  render(fight);
  for(let i=0;i<1800;i++) stepItems(fight,wall,ground);
  render(fight);
  assert.equal(fight.utilities.length,0);
});
test('open gate stays visible beside the entrance and reverses without teleporting',()=>{
  const scene = new T.Scene();
  const gate = {...p,floor:0,sign:-1,gate:true,width:1.8,open:false};
  const update = entrances(scene,[gate]);
  const panel = scene.children[0];
  update(p,1);
  assert.equal(panel.position.x,0);
  gate.open = true;
  update(p,8);
  assert.ok(panel.position.x>0 && panel.position.x<gate.width);
  update(p,8);
  assert.ok(panel.visible && panel.position.x>gate.width);
  gate.open = false;
  update(p,16);
  assert.equal(panel.position.x,0);
});
