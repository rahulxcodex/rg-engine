import * as T from 'three';
import {clone} from 'three/addons/utils/SkeletonUtils.js';

export function fieldImpacts(scene, herd, source) {
  const actors = [];
  function createActor() {
    const model=clone(source);
    scene.add(model);
    const mixer=new T.AnimationMixer(model);
    const actions=new Map(source.animations.map(clip=>[clip.name,mixer.clipAction(clip)]));
    return {model,mixer,actions};
  }
  const debris=new T.InstancedMesh(new T.BoxGeometry(),new T.MeshStandardMaterial({roughness:1}),96);
  debris.frustumCulled=false;
  scene.add(debris);
  const chip=new T.Object3D();
  const color=new T.Color();
  return (fight,p) => {
    let count=0;
    if (fight) for (const d of herd) {
      if (Math.hypot(d.x-p.x,d.z-p.z)>80) continue;
      const actor=actors[count] ??= createActor();
      count++;
      const {model,mixer,actions}=actor;
      model.visible=true;
      model.position.set(d.x,d.y,-d.z);
      const death=fight.downDeer?.[d.id];
      const startled=fight.ticks>=d.alert && fight.ticks-d.alert<44;
      const name=death!=null?'Deer_Death':startled?'Deer_React_Startle':'Deer_Idle_Look';
      const action=actions.get(name);
      if (actor.action!==action) {
        mixer.stopAllAction();
        actor.action=action;
        action.play();
      }
      const time=(fight.ticks-(death ?? (startled?d.alert:0)))/60;
      const duration=action.getClip().duration;
      action.time=death!=null?Math.min(duration-.001,Math.max(0,time)):time%duration;
      mixer.update(0);
    }
    for (;count<actors.length;count++) actors[count].model.visible=false;
    debris.count=0;
    for (const hit of fight?.impacts ?? []) {
      const t=(fight.ticks-hit.tick)/60;
      if (t<0 || t>.6) continue;
      const wood=['bark','timber'].includes(hit.kind);
      for (let i=0;i<12;i++) {
        const lateral=Math.sin(i*17)*1.7, back=.6+(i%4)*.5;
        chip.position.set(hit.x-hit.dx*.08+t*(hit.dz*lateral-hit.dx*back),
          hit.y+t*(.8+i%5*.55)-5*t*t,-hit.z+hit.dz*.08+t*(hit.dx*lateral+hit.dz*back));
        const size=(.6-t)*(.035+(i%3)*.02);
        chip.scale.set(size,size*(wood?3:1),size*.6);
        chip.rotation.set(t*13,i+t*9,t*i);
        chip.updateMatrix();
        debris.setMatrixAt(debris.count,chip.matrix);
        color.set(wood?0xd09b60:hit.kind==='earth'?0x80644b:0xc4b8a4).multiplyScalar(.5+i*.08);
        debris.setColorAt(debris.count++,color);
      }
    }
    debris.instanceMatrix.needsUpdate=true;
    if (debris.instanceColor) debris.instanceColor.needsUpdate=true;
  };
}
