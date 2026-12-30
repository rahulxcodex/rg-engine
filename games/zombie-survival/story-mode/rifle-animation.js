import { AnimationMixer, LoopOnce, Vector3, Object3D } from 'three';

// Sample from gameplay countdowns so pauses, saves and proxy swaps keep their phase.
export function bindRifle(model, clips) {
  const mixer = new AnimationMixer(model);
  const actions = new Map();
  // Some exports include unrelated actions from the Blender lineup.
  const rig = model.children?.find(node => /_Rig$/.test(node.name));
  const prefix = rig?.name.replace(/_Rig$/, '_');
  for (const clip of clips) {
    if (prefix && !clip.name.startsWith(prefix)) continue;
    const key = clip.name.match(/_(fire|reload_(?:empty|partial|tactical))$/i)?.[1];
    if (!key) continue;
    const action = mixer.clipAction(clip);
    action.setLoop(LoopOnce, 1);
    action.clampWhenFinished = true;
    actions.set(key.toLowerCase().replace('partial','tactical'), action);
  }
  let current;
  return ({ reload, rounds, shot, reloadDuration = 96 }) => {
    const name = reload ? (rounds ? 'Reload_Tactical' : 'Reload_Empty') : shot ? 'Fire' : null;
    const next = actions.get(name?.toLowerCase()) ?? (reload ? actions.get('reload_tactical') : undefined);
    if (next !== current) {
      current?.stop();
      current = next;
      current?.play();
    }
    if (!current) return;
    current.time = current.getClip().duration * (1 - (reload ? Math.min(1, reload / (reloadDuration || 96)) : shot / 6));
    mixer.update(0);
  };
}

// These two source rigs point along +X. Rotate the rig below the view pose
// so per-frame aim and recoil cannot overwrite the conversion to camera -Z.
export function orientWeapon(scene, name) {
  if (name === 'art04_p15_sidearm_rigged' || name === 'art17_service_rifle_rigged') {
    for (const child of scene.children) child.rotateOnWorldAxis(new Vector3(0,1,0),Math.PI/2);
  }
  // The P15's loaded magazine is exported behind the grip in the rest pose.
  const mag = scene.getObjectByName('service_pistol_magazine_loaded');
  if (mag) {
    const delta = new Vector3(0,-0.012,-0.097);
    delta.applyQuaternion(mag.parent.getWorldQuaternion(mag.quaternion.clone()).invert());
    mag.position.add(delta);
  }
  // Loose ammunition in the source layout is separate from the moving slide.
  for (const part of ['service_pistol_bullet','bolt_action_rifle_7_62_bullet_54mm']) {
    const mesh = scene.getObjectByName(part);
    if (mesh) mesh.visible = false;
  }
  // Older rigs lack named palm anchors. Positions are in view-model metres.
  const support = {
    art03_s8_breacher_rigged: [-0.01,-0.035,-0.28],
    art04_p15_sidearm_rigged: [0,-0.025,-0.005],
    art17_service_rifle_rigged: [0,-0.002,-0.12],
    art17_coil_carbine_rigged: [0,-0.035,-0.25],
    art17_rescue_bow_rigged: [0,0,-0.025],
    art17_flare_pistol_rigged: [0,-0.04,0],
  }[name];
  if (support && !scene.getObjectByName('SupportSocket')) {
    const palm = new Object3D();
    palm.name = 'SupportSocket';
    palm.position.set(...support);
    scene.add(palm);
  }
  scene.updateMatrixWorld(true);
}
