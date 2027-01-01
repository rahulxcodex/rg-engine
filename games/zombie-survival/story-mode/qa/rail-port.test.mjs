import test from 'node:test';
import assert from 'node:assert/strict';
import { advanceCoach, shadowCourier, arenaStep, checkAction, exposeLane, weakPoint } from '../rail-port.js';

test('Pipe requires two separate vibration windows in the same cycle',()=>{
  const fight={ticks:3}, q={timing:'pipe'};
  assert.ok(checkAction(q,false,fight));
  fight.ticks=17;
  assert.ok(checkAction(q,false,fight));
  fight.ticks=71;
  assert.equal(checkAction(q,false,fight),'');
  assert.ok(checkAction(q,false,fight));
});

for (const [boss,timing,ticks,damage] of [['B01','lantern',96,240],['B02','sweep',78,180],['B10','stamp',84,160]]) {
  test(boss+' tell, checkpoint, dodge and resolution paths',()=>{
    const q={boss,id:timing,timing};
    let fight={hp:100};
    for(let i=0;i<ticks-1;i++) arenaStep(q,fight,1,{});
    assert.ok(checkAction(q,false,fight));
    fight=structuredClone(fight);
    arenaStep(q,fight,2.2,{});
    assert.equal(checkAction(q,false,fight),'');
    assert.equal(fight.hp,100);
    const finish={boss,damage,id:'finish'};
    arenaStep(finish,fight,1,{});
    assert.equal(checkAction(finish,false,fight),'');
    assert.ok(checkAction(finish,true,fight));
    const shot={damage:240,rounds_fired:1};
    assert.equal(weakPoint(finish,fight,shot,false),false);
    weakPoint(finish,fight,shot,true);
    if(boss==='B02') {
      assert.equal(fight.arena.damage,90);
      weakPoint(finish,fight,shot,true);
    }
    assert.equal(checkAction(finish,true,fight),'');
  });
}
test('S07 seals one wader lane or covers only the first missed grapple',()=>{
  const q={boss:'B02',timing:'sweep',id:'port'};
  const fight={hp:100,walkers:[]};
  exposeLane(q,fight,{7:'ChoiceA'},()=>false);
  assert.equal(fight.walkers.length,0);
  exposeLane({...q,id:'starboard'},fight,{7:'ChoiceA'},()=>false);
  assert.equal(fight.walkers.length,1);
  for(let i=0;i<78;i++) arenaStep(q,fight,1,{7:'ChoiceB'});
  assert.equal(fight.hp,100);
  for(let i=0;i<79;i++) arenaStep(q,fight,1,{7:'ChoiceB'});
  assert.equal(fight.hp,85);
  assert.equal(fight.arena.misses,2);
});

test('Coach requires a push and the courier reacts to a close approach',()=>{
  const fight={}, start={x:0,z:0}, end={x:6,z:0};
  advanceCoach(fight,end,start,end);
  assert.equal(fight.coachX,undefined);
  for (let i=0;i<180;i++) advanceCoach(fight,{x:i*0.04,z:0},start,end);
  assert.equal(fight.coachX,6);
  for (let i=0;i<200;i++) shadowCourier(fight,{x:-5+i*0.035,z:0},end);
  assert.equal(fight.courier.x,6);
  assert.equal(fight.courier.spotted,false);
  delete fight.courier;
  shadowCourier(fight,start,end);
  assert.equal(fight.courier.spotted,true);
});
