import {test} from 'node:test';
import assert from 'node:assert/strict';
import {fieldShot} from '../field-wildlife.js';
import {combat,encounter,restoreEncounter} from '../encounter.js';

const deer={x:0,z:10,y:0,id:'test'};
function shot(cover, height=.85, trees=[], kind='solid') {
  const world={herd:[{...deer}],trees,ground:()=>0};
  const fight=encounter();
  fight.ticks=90;
  const solid=(_,z)=>Math.abs(z-cover)<.1;
  solid.material=()=>kind;
  const hit=fieldShot(world,fight,{x:0,z:0,yaw:0},solid,20,()=>({impactY:height}));
  return {hit,fight};
}
test('trunks, walls and doors stop shots before wildlife',()=>{
  assert.equal(shot(4,1,[{x:0,z:4,type:'pine'}]).hit.kind,'bark');
  assert.equal(shot(4).hit.kind,'masonry');
  assert.equal(shot(4,1,[],'timber').hit.kind,'timber');
  assert.equal(shot(4).fight.downDeer,undefined);
  assert.equal(shot(4,8).hit,undefined);
});
test('deer death persists and shots above miss',()=>{
  const {hit,fight}=shot(18);
  assert.equal(hit.kind,'deer');
  assert.equal(restoreEncounter(structuredClone(fight)).downDeer.test,90);
  assert.equal(shot(18,2).hit.kind,'masonry');
});
test('a live weapon dispatches one impact with ballistic height',()=>{
  const fight=encounter();
  fight.rounds=2;
  const world={herd:[],trees:[],ground:()=>0};
  const p={x:0,z:0,yaw:0,pitch:0};
  const solid=Object.assign((x,z)=>z>=5,{material:()=>'timber'});
  const result=combat(fight,p,'KeyF',solid,false,1.6,null,world.ground,
    (range,arc)=>fieldShot(world,fight,p,solid,range,arc));
  assert.equal(result,'Timber');
  assert.equal(fight.impacts.length,1);
  assert.ok(fight.impacts[0].y>1.4);
});
