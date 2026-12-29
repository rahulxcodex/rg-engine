import { AnimationMixer, LoopOnce } from 'three';

// Sample from gameplay countdowns so pauses, saves and proxy swaps keep their phase.
export function bindRifle(model, clips) {
  const mixer = new AnimationMixer(model);
  const actions = new Map();
  for (const clip of clips) {
    const action = mixer.clipAction(clip);
    action.setLoop(LoopOnce, 1);
    action.clampWhenFinished = true;
    actions.set(clip.name, action);
  }
  let current;
  return ({ reload, rounds, shot }) => {
    const name = reload ? (rounds ? 'Reload_Tactical' : 'Reload_Empty') : shot ? 'Fire' : null;
    const next = actions.get('ART02_AR30_' + name);
    if (next !== current) {
      current?.stop();
      current = next;
      current?.play();
    }
    if (!current) return;
    current.time = current.getClip().duration * (1 - (reload ? reload / 96 : shot / 6));
    mixer.update(0);
  };
}
