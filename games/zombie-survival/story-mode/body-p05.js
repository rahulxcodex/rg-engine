import * as T from 'three';
import { bindInfectedPerformance, applyInfectedPerformance } from './performance-infected.js';

// Verlet particles in model-local metres, with a unilateral floor constraint.
export function collapse(points, velocity) {
  const joints = points.map((p) => p.clone());
  const before = points.map((p) => p.clone().addScaledVector(velocity, -1 / 60));
  const lengths = joints.slice(1).map((p, i) => p.distanceTo(joints[i]));
  let quiet = 0;
  return {
    joints,
    get asleep() {
      return quiet >= 30;
    },
    step() {
      if (this.asleep) return;
      for (const [i, p] of joints.entries()) {
        const v = p
          .clone()
          .sub(before[i])
          .multiplyScalar(p.y <= 0.061 ? 0.65 : 0.97);
        before[i].copy(p);
        p.add(v);
        p.y -= 9.81 / 3600;
      }
      for (let pass = 0; pass < 8; pass++) {
        for (const [i, l] of lengths.entries()) {
          const a = joints[i],
            b = joints[i + 1],
            delta = b.clone().sub(a);
          const correction = (delta.length() - l) * 0.5;
          delta.normalize().multiplyScalar(correction);
          a.add(delta);
          b.sub(delta);
        }
        for (const p of joints) p.y = Math.max(0.06, p.y);
      }
      quiet = joints.every((p, i) => p.distanceToSquared(before[i]) < 1e-6) ? quiet + 1 : 0;
    },
  };
}
export function dress(model, index, kindOverride = null) {
  model.traverse((o) => {
    if (o.name.endsWith('_Rig')) {
      o.position.x = 0;
      o.position.z = 0;
    }
    if (!o.isMesh) return;
    const garment = /Garment/.test(o.name);
    if (!garment && !/Body/.test(o.name)) return;
    const m = (o.material = o.material.clone());
    m.color.multiplyScalar([1, 0.78, 0.92][index % 3]);
    if (garment) {
      m.color.multiply(new T.Color([0xb6b29c, 0x969fa8, 0x9d7963][index % 3]));
      m.onBeforeCompile = (shader) => {
        shader.fragmentShader = shader.fragmentShader.replace(
          '#include <map_fragment>',
          `#include <map_fragment>
 #ifdef USE_MAP
 vec2 patchUV=fract(vMapUv*4.)-.5;
 if(abs(patchUV.y+.06*sin(patchUV.x*24.))<.018 && abs(patchUV.x)<.16) discard;
 #endif`,
        );
      };
    }
  });
  return bindInfectedPerformance(model, kindOverride, index);
}
export function animate(c, w, dt) {
  const moved = Math.hypot(w.x - (c.x ?? w.x), w.z - (c.z ?? w.z));
  c.x = w.x;
  c.z = w.z;
  if (c.spineRest) c.spineRest.bone.quaternion.copy(c.spineRest.rotation);
  if (w.pose === 'Walk' && c.action) {
    c.action.timeScale = Math.min(2.5, moved / Math.max(0.001, dt) / 1.34);
  }
  if (c.plant) c.plant.bone.position.copy(c.plant.rest);
  c.mixer.update(dt);
  if (w.pose === 'Walk' && c.action && w.hp > 0) {
    const phase = c.action.time / c.action.getClip().duration;
    const bone = c.m.getObjectByName(phase < 0.5 ? 'foot_l' : 'foot_r');
    if (bone) {
      c.m.updateMatrixWorld(true);
      const rest = bone.position.clone();
      if (c.plant?.bone !== bone || moved > 0.3)
        c.plant = { bone, anchor: bone.getWorldPosition(new T.Vector3()) };
      c.plant.rest = rest;
      const local = bone.parent.worldToLocal(c.plant.anchor.clone());
      // A fast pivot or missed frame must not stretch the ankle off the shin.
      const delta=local.sub(rest);
      const maxOffset=.115 / Math.max(.001,bone.parent.getWorldScale(new T.Vector3()).x);
      bone.position.add(delta.clampLength(0,maxOffset));
    }
  } else c.plant = null;
  for (const limb of ['arm', 'leg']) {
    const bone = c.m.getObjectByName(limb === 'arm' ? 'upperarm_l' : 'thigh_l');
    if (c[limb]) c[limb].visible = !!w[limb];
    if (!bone || !w[limb]) continue;
    bone.rotation.z = limb === 'arm' ? -0.7 : 0.32;
    if (!c[limb]) {
      const scar = new T.Mesh(
        new T.SphereGeometry(0.075, 8, 6),
        new T.MeshStandardMaterial({ color: 0x561719 }),
      );
      bone.add(scar);
      c[limb] = scar;
    }
  }
  if (w.hp > 0) {
    const spine = c.m.getObjectByName('spine_02');
    const turn = w.yaw - (c.yaw ?? w.yaw);
    c.yaw = w.yaw;
    c.spineRest=null;
    if (spine && c.action && w.pose === 'Walk') {
      c.spineRest={bone:spine,rotation:spine.quaternion.clone()};
      const bank=T.MathUtils.clamp(Math.sin(turn)/Math.max(dt,1/60)*.045,-.24,.24);
      c.lean=T.MathUtils.damp(c.lean ?? 0,bank,9,dt);
      const phase=c.action.time/c.action.getClip().duration*Math.PI*2;
      spine.rotateZ(c.lean+(w.leg ? .18 : .055)*Math.sin(phase));
      spine.rotateX(.065+.035*Math.cos(phase*2));
    }
    applyInfectedPerformance(c, w, dt);
    return;
  }
  applyInfectedPerformance(c, w, dt);
  const pelvis = c.m.getObjectByName('pelvis'),
    head = c.m.getObjectByName('head');
  if (!pelvis || !head) return;
  if (!c.body) {
    const local = (o) => c.m.worldToLocal(o.getWorldPosition(new T.Vector3()));
    const start = local(pelvis);
    const v = new T.Vector3(0, 0, Math.min(4, (w.force ?? 20) / 12));
    v.applyAxisAngle(
      new T.Vector3(0, 1, 0),
      (({ Left: 1, Back: 2, Right: -1 }[w.hit] ?? 0) * Math.PI) / 2,
    );
    c.body = collapse([start, local(c.m.getObjectByName('spine_03')), local(head)], v);
    c.start = start;
    c.elapsed = 0;
  }
  c.elapsed += Math.min(dt, 0.1);
  while (c.elapsed >= 1 / 60) {
    c.body.step();
    c.elapsed -= 1 / 60;
  }
  const [hip, , top] = c.body.joints;
  const axis = top.clone().sub(hip).normalize();
  const rotation = new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 1, 0), axis);
  const rig = pelvis.parent.parent;
  if (!rig.name.endsWith('_Rig')) return;
  c.origin ??= rig.position.clone();
  rig.quaternion.copy(rotation);
  rig.position.copy(c.origin).sub(c.start).applyQuaternion(rotation).add(hip);
}
