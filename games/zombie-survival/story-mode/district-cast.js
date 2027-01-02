import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { bindCastPerformance, resolveCastId } from './performance-cast.js';

// Witness locations follow the campaign casting table. Survey also exposes the
// principal rigs without introducing them early in the story.
const witnesses = {
  L1: 'Ota_Fen', H2: 'Bela_Ilyan', E1: 'Kim_Quill', B3: 'Sal_Mendel',
  F2: 'Pavel_Din', K4: 'Mira_Kale', L2: 'Yara_Severn', H1: 'Vik_Leto',
  G3: 'Eda_Noll', E2: 'Yun_Bale', A3: 'Tavi_Moss',
};
const principals = {
  I1_lev: 'Lev_Orra',
  I1: 'Inez', I4: 'Deni', I2: 'LadderWorker', K1: 'Bo_Ender', G1: 'Min_Roe',
  J1: 'Nara_Pham', D1: 'Rafi_Pell', F1: 'Oren_Saye', D4: 'Ana_Orra',
};

export function animateCast(model, clips, options = {}) {
  const id = resolveCastId(options.id ?? options.name ?? model.name);
  if (id) {
    const perf = bindCastPerformance(model, id, clips, options);
    const fn = (seconds, speaking, look, perfState = {}) => perf.update(seconds, speaking, look, perfState);
    fn.perf = perf;
    return fn;
  }
  const mixer = new T.AnimationMixer(model);
  const action = suffix => mixer.clipAction(clips.find(c => c.name.endsWith(suffix))).play();
  const idle = action('_Idle');
  const walk = clips.some(c => c.name.endsWith('_Walk')) ? action('_Walk') : null;
  const talk = action('_Talk_Gesture');
  const head = model.getObjectByName('head');
  const gaze = new T.Quaternion();
  const base = head.quaternion.clone();
  const y = new T.Vector3(0, 1, 0);
  return (seconds, speaking, look, perfState = {}) => {
    const moving = perfState.mode === 'traversal' || (perfState.speed ?? 0) > 0.15;
    const wWalk = moving && walk ? 0.92 : 0;
    const wTalk = speaking ? 0.88 : 0;
    idle.setEffectiveWeight(Math.max(0, 1 - Math.max(wWalk, wTalk)));
    if (walk) walk.setEffectiveWeight(wWalk);
    talk.setEffectiveWeight(wTalk);
    head.quaternion.copy(base);
    mixer.setTime(seconds);
    base.copy(head.quaternion);
    head.quaternion.multiply(gaze.setFromAxisAngle(y, Math.max(-0.4, Math.min(0.4, look))));
  };
}

export function districtCast(scene, world) {
  const loader = new GLTFLoader();
  const actors = Object.entries({ ...witnesses, ...principals }).flatMap(([id, name]) => {
    const siteKey = id.replace(/_lev$/, '');
    const site = world.byId.get(siteKey);
    if (!site) return [];
    const offsetX = id === 'I1_lev' ? 0.6 : 2.3;
    return [{ id, name, x: site.x + offsetX, z: site.z - 13 }];
  });
  // Keep a field contact beside the current objective until their exchange ends.
  return (p, seconds, campaign, contact, cue, env = {}) => {
    for (const actor of actors) {
      const { id, name } = actor;
      const assigned = campaign && contact?.name === name.split('_')[0];
      const x = assigned ? contact.x + 1.4 : actor.x;
      const z = assigned ? contact.z + 0.6 : actor.z;
      const distance = Math.hypot(p.x - x, p.z - z);
      const visible = distance < 32 && (!campaign || assigned || !!witnesses[id]);
      if (actor.model) actor.model.visible = visible;
      if (!visible) {
        // P4 meshes carry their own skins and textures. Do not retain the whole
        // cast after travelling through the districts.
        if (actor.model && distance > 80) {
          actor.animate?.perf?.dispose?.();
          scene.remove(actor.model);
          const resources = new Set();
          actor.model.traverse(node => {
            if (!node.isMesh) return;
            resources.add(node.geometry);
            resources.add(node.material);
            if (node.skeleton) resources.add(node.skeleton);
            for (const value of Object.values(node.material))
              if (value?.isTexture) resources.add(value);
          });
          for (const resource of resources) resource.dispose();
          actor.model = actor.loading = actor.animate = null;
        }
        continue;
      }
      if (!actor.loading) {
        actor.loading = loader.loadAsync(new URL('P4_' + name + '.glb', import.meta.url).href).then(({ scene: model, animations }) => {
          actor.animate = animateCast(model, animations, { name, lowDetail: !!env.low });
          model.position.set(x, world.ground(x, z), -z);
          model.visible = false;
          actor.model = model;
          scene.add(model);
        }).catch(error => console.warn('Unable to load', name, error));
      }
      if (!actor.model) continue;
      actor.model.position.set(x,world.ground(x,z),-z);
      const facing = Math.atan2(p.x - x, z - p.z);
      actor.model.rotation.y = facing * 0.8;
      const speaking = assigned && cue?.text?.includes(contact.name + ' · ');
      const perfState = {
        mode: env.mode ?? (speaking ? 'conversation' : 'idle'),
        lighting: env.lowLight ? 'low_light' : speaking ? 'close_conversation' : 'daylight',
        lowDetail: !!env.low,
        paActive: !!env.paActive,
        admitted: !!env.admitted,
        rescued: !!env.rescued,
      };
      actor.animate(seconds, speaking || (name === 'Ota_Fen' && p.local?.event === 'L1_beached_row'), facing * 0.2, perfState);
    }
  };
}
