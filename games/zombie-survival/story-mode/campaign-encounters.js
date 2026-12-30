import {spawn,specs} from './infected-p05.js';
import {createDirectorState,selectActiveDirectors,stepDirector} from './encounter-director.js';

const kinds=Object.keys(specs);
export function districtWave(fight,state,p,world,solid) {
  const mission=state.mission;
  if(!mission || mission<3) return;
  if(fight.ticks < fight.calmUntil) return;
  const cleared=fight.clearedWaves??=[];
  if(fight.wave){
    if(fight.walkers.some(w=>w.hp>0)){
      if(Math.hypot(p.x-fight.wave.x,p.z-fight.wave.z)<125) return;
    } else {
      if(!cleared.includes(fight.wave.id)) cleared.push(fight.wave.id);
      fight.calmUntil=fight.ticks+360;
      fight.wave=null;
      fight.walkers=[];
      return;
    }
    fight.wave=null;
  }
  fight.walkers=[];
  const candidates=[];
  for(const e of world.layout.encounters){
    const side=e.beat.startsWith('S');
    const m=side ? (e.beat==='S18'?18:3) : Number(e.beat.slice(1,3));
    if(m<3 || m>mission || (m===mission && !side && e.beat.charCodeAt(3)-65>state.beat)) continue;
    const site=world.byId.get(e.site);
    if(!site || Math.hypot(p.x-site.x,p.z-site.z)>55) continue;
    const allowedKinds=e.units.flatMap(([code,n])=>Array(n).fill(kinds[Number(code.slice(3))-1]));
    candidates.push({id:e.beat,mission:m,center:site,radiusM:55,allowedKinds,
      maxActive:allowedKinds.length,cue:e.cue});
  }
  candidates.push(...selectActiveDirectors(mission,p,world));
  const dir=candidates.find(d=>!cleared.includes(d.id));
  if(!dir) return;
  const points=stepDirector(createDirectorState(),dir,p,world,fight.ticks);
  function unsuitable(x,z){
    const d=Math.hypot(x-p.x,z-p.z);
    const ahead=(x-p.x)*Math.sin(p.yaw??0)+(z-p.z)*Math.cos(p.yaw??0);
    return solid(x,z) || d<9 || (d<30 && ahead>0.72*d) ||
      fight.walkers.some(w=>Math.hypot(w.x-x,w.z-z)<1.5);
  }
  for(const point of points){
    let {x,z}=point;
    for(let i=0;i<48 && unsuitable(x,z);i++){
      x=dir.center.x+24*Math.cos(i*2.4+fight.walkers.length);
      z=dir.center.z+24*Math.sin(i*2.4+fight.walkers.length);
    }
    if(unsuitable(x,z)) continue;
    const kind=specs[point.kind]?.debut<=mission ? point.kind : 'Walker';
    const w=spawn(kind,fight.walkers.length,x,z,mission);
    fight.walkers.push({...w,home:[x,z]});
  }
  if(fight.walkers.length) fight.wave={id:dir.id,x:dir.center.x,z:dir.center.z,cue:dir.cue};
}
