import * as T from 'three';
import { clone } from 'three/addons/utils/SkeletonUtils.js';
import { BOSS_SPECS, activeBossWaypoint } from './boss-encounters.js';
import { bindBossPerformance } from './performance-bosses.js';

function pickClip(animations, preferred) {
  for (const name of preferred) {
    const clip = animations.find((c) => c.name.endsWith('_' + name));
    if (clip) return clip;
  }
  return animations[0] ?? null;
}

// One streamed rig per active arena (B01–B10). Render the simulation's tell from its saved cursor.
export function stageBoss(scene, stream, ground) {
  let key, rig, mixer, source, action, perf;
  const light = new T.Mesh(new T.SphereGeometry(0.14, 12, 8), new T.MeshBasicMaterial());
  scene.add(light);
  return (p, q, fight, dt) => {
    const enc = q?.boss && fight?.p0Bosses?.[q.boss];
    const wp = enc ? activeBossWaypoint(enc) : null;
    const anchor = wp ?? q;
    const active = q?.boss && Math.hypot(anchor.x - p.x, anchor.z - p.z) < 75;
    const next = active ? 'districts/boss_' + q.boss : null;
    light.visible = !!active;
    if (key !== next) {
      if (perf) { perf.dispose(); perf = null; }
      if (rig) scene.remove(rig);
      if (key) stream.release(key, 'boss');
      rig = source = mixer = action = null;
      key = next;
      if (key) stream.request(key, 'boss', anchor).catch((error) => console.warn('Boss asset unavailable', error));
    }
    if (!active) return;
    const a = fight.arena?.id === q.id ? fight.arena : null;
    const warning = enc ? enc.tellLeft > 0 && !enc.windowReady : a?.left > 0;
    const ready = enc ? enc.windowReady : a?.ready;
    const x = anchor.x,
      z = anchor.z + 0.8;
    const y = ground(x, z);
    light.material.color.setHex(warning ? 0xff5025 : ready ? 0x62f09a : 0xffda87);
    light.position.set(x + 0.5 * Math.sin(fight.ticks * 0.07), y + (warning ? 2.1 : 1.35), -z);
    if (!rig) {
      source = stream.get(key);
      if (!source) return;
      rig = clone(source);
      const height = new T.Box3().setFromObject(rig).getSize(new T.Vector3()).y;
      if (height > 0) rig.scale.multiplyScalar((q.boss === 'B08' ? 3.8 : 2.14) / height);
      mixer = new T.AnimationMixer(rig);
      perf = bindBossPerformance(rig, q.boss);
      scene.add(rig);
    }
    rig.position.set(x, y, -z);
    rig.rotation.y = Math.atan2(p.x - x, z - p.z);
    const preferred = warning
      ? ['Telegraph', 'Attack', 'Idle']
      : ready
        ? ['Stagger', 'PhaseChange', 'Idle']
        : q.damage
          ? ['WeakPoint_Expose', 'Attack', 'Idle']
          : ['Idle'];
    const clip = pickClip(source.animations, preferred);
    if (clip && action?.getClip() !== clip) {
      action?.stop();
      action = mixer.clipAction(clip).reset().play();
    }
    if (warning && clip) {
      const spec = BOSS_SPECS[q.boss];
      const base = spec?.tellTicks ?? 90;
      const slower = enc ? enc.slower : a?.slow;
      const left = enc ? enc.tellLeft : a.left;
      const duration = base * (slower ? (spec?.slowScale ?? 1.4) : 1);
      mixer.setTime(clip.duration * Math.max(0, Math.min(1, 1 - left / duration)));
    } else {
      mixer.update(dt);
    }
    if (perf) {
      const caneSurface = q.boss === 'B03' ? (enc?.inner?.railHit ? 'tile' : 'wood') : undefined;
      perf.update((fight.ticks ?? 0) / 60, {
        phase: enc?.phase ?? 1,
        warning,
        ready,
        resolution: enc?.resolution ?? null,
        inner: enc?.inner ?? {},
        caneSurface,
      });
    }
  };
}
