import * as T from 'three';
import { clone } from 'three/addons/utils/SkeletonUtils.js';

// One streamed rig per active arena. Render the simulation's tell from its saved cursor.
export function stageBoss(scene, stream, ground) {
  let key, rig, mixer, source, action;
  const light = new T.Mesh(new T.SphereGeometry(0.14,12,8), new T.MeshBasicMaterial());
  scene.add(light);
  return (p,q,fight,dt) => {
    const active = q?.boss && Math.hypot(q.x-p.x,q.z-p.z)<65;
    const next = active ? 'districts/boss_'+q.boss : null;
    light.visible = !!active;
    if (key !== next) {
      if (rig) scene.remove(rig);
      if (key) stream.release(key,'boss');
      rig = source = mixer = action = null;
      key = next;
      if (key) stream.request(key,'boss',q).catch(error=>console.warn('Boss asset unavailable',error));
    }
    if (!active) return;
    const a = fight.arena?.id===q.id ? fight.arena : null;
    const warning = a?.left > 0;
    const x=q.x, z=q.z+0.8;
    const y=ground(x,z);
    light.material.color.setHex(warning ? 0xff5025 : 0xffda87);
    light.position.set(x+0.5*Math.sin(fight.ticks*0.07),y+(warning?2.1:1.35),-z);
    if (!rig) {
      source=stream.get(key);
      if (!source) return;
      rig=clone(source);
      const height=new T.Box3().setFromObject(rig).getSize(new T.Vector3()).y;
      if (height>0) rig.scale.multiplyScalar(2.14/height);
      mixer=new T.AnimationMixer(rig);
      scene.add(rig);
    }
    rig.position.set(x,y,-z);
    rig.rotation.y=Math.atan2(p.x-x,z-p.z);
    const name = warning ? 'Telegraph' : a?.ready ? 'Stagger' : q.damage ? 'WeakPoint_Expose' : 'Idle';
    const clip=source.animations.find(c=>c.name.endsWith('_'+name));
    if (clip && action?.getClip()!==clip) {
      action?.stop();
      action=mixer.clipAction(clip).reset().play();
    }
    if (warning && clip) {
      const duration=({B01:96,B02:78,B10:84})[q.boss]*(a.slow?1.5:1);
      mixer.setTime(clip.duration*(1-a.left/duration));
    } else mixer.update(dt);
  };
}
