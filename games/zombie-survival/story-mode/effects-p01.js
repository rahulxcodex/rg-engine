import * as T from 'three';
import { noise, shelter } from './lighting-p01.js';

export function effects(scene, camera, world) {
  const rain = new T.BufferGeometry();
  const drops = new T.BufferAttribute(new Float32Array(512 * 6), 3);
  rain.setAttribute('position', drops);
  const streaks = new T.LineSegments(
    rain,
    new T.LineBasicMaterial({ color: 0xbad9eb, transparent: true, opacity: 0.35, depthWrite: false }),
  );
  streaks.frustumCulled = false;
  scene.add(streaks);
  const particles = Array.from({ length: 128 }, () => ({ until: 0, velocity: new T.Vector3() }));
  const sprites = new T.InstancedMesh(
    new T.SphereGeometry(1, 5, 4),
    new T.MeshBasicMaterial(),
    particles.length,
  );
  sprites.frustumCulled = false;
  scene.add(sprites);
  const disc = new T.CircleGeometry(0.045, 9);
  const ink = new T.MeshBasicMaterial({
    color: 0x241d18,
    polygonOffset: true,
    polygonOffsetFactor: -1,
    polygonOffsetUnits: -2,
  });
  const marks = Array.from({ length: 64 }, () => {
    const m = new T.Mesh(disc, ink);
    m.visible = false;
    scene.add(m);
    return m;
  });
  const ray = new T.Raycaster(),
    forward = new T.Vector3(0, 0, 1),
    pose = new T.Object3D();
  let cursor = 0,
    regular = 0,
    important = 0;
  const colliders = [];
  // Persist static fixture damage within the current browser session. Key
  // by building and child path because catalog meshes reuse names.
  const fixtures = new Map();
  const paths = new WeakMap();
  function index(node, path) {
    if (node.isMesh) {
      fixtures.set(path, node);
      paths.set(node, path);
    }
    node.children.forEach((child, i) => index(child, path + '/' + i));
  }
  for (const model of scene.children) if (model.userData.damageSite) index(model, model.userData.damageSite);
  const storageKey = 'second-bell:metal-marks:v1';
  try {
    const saved = JSON.parse(globalThis.sessionStorage?.getItem(storageKey) ?? '[]');
    for (const { path, position, rotation, scale } of saved.slice(-16)) {
      const object = fixtures.get(path);
      if (
        !object ||
        !Array.isArray(position) ||
        position.length !== 3 ||
        !Array.isArray(rotation) ||
        rotation.length !== 4 ||
        ![...position, ...rotation, scale].every(Number.isFinite) ||
        scale <= 0
      )
        continue;
      const mark = marks[48 + (important++ % 16)];
      object.add(mark);
      mark.position.fromArray(position);
      mark.quaternion.fromArray(rotation).normalize();
      mark.scale.setScalar(scale);
      mark.visible = true;
      mark.userData.surface = 'metal';
    }
  } catch {
    /* Storage can be disabled or contain a stale record. */
  }
  function saveMarks() {
    const saved = marks
      .slice(48)
      .filter((m) => paths.has(m.parent))
      .map((m) => ({
        path: paths.get(m.parent),
        position: m.position.toArray(),
        rotation: m.quaternion.toArray(),
        scale: m.scale.x,
      }));
    try {
      globalThis.sessionStorage?.setItem(storageKey, JSON.stringify(saved));
    } catch {
      /* The in-memory pool still works when storage is unavailable. */
    }
  }
  function fire(seconds) {
    colliders.length = 0;
    scene.updateMatrixWorld();
    scene.traverseVisible((o) => {
      if (
        o.isMesh &&
        !o.isInstancedMesh &&
        !o.isSkinnedMesh &&
        o.material.depthWrite &&
        o.geometry !== disc &&
        !o.material.isShaderMaterial
      )
        colliders.push(o);
    });
    ray.setFromCamera({ x: 0, y: 0 }, camera);
    ray.far = 65;
    const hit = ray.intersectObjects(colliders, false)[0];
    if (!hit || !hit.face) return;
    const { object, point, face } = hit;
    const normal = face.normal.clone().applyNormalMatrix(new T.Matrix3().getNormalMatrix(object.matrixWorld));
    if (normal.dot(ray.ray.direction) >= 0) return;
    const metal = object.material.metalness > 0.55 || /metal|steel/i.test(object.material.name);
    // Reserve a separate ring for damage to permanent metal fixtures.
    const mark = marks[metal ? 48 + (important++ % 16) : regular++ % 48];
    object.add(mark);
    mark.visible = true;
    mark.userData.surface = metal ? 'metal' : 'masonry';
    mark.position.copy(object.worldToLocal(point.clone()));
    mark.quaternion.setFromUnitVectors(forward, face.normal);
    mark.scale.setScalar(1 / object.getWorldScale(new T.Vector3()).x);
    if (metal) saveMarks();
    for (let i = 0; i < (hit.distance > 25 ? 3 : 12); i++) {
      const p = particles[cursor++ % particles.length];
      p.origin = point;
      p.start = seconds;
      p.smoke = i % 4 === 0;
      p.until = seconds + (p.smoke ? 0.85 : 0.34);
      p.velocity
        .set(noise(cursor) - 0.5, noise(cursor + 1), noise(cursor + 2) - 0.5)
        .add(normal)
        .multiplyScalar(p.smoke ? 0.35 : 2);
      p.color = p.smoke ? 0x776e65 : metal ? 0xffb14e : 0xaa9478;
    }
  }
  function update({ seconds, rain: amount, wind }) {
    let count = 0;
    const eye = camera.position;
    const nearby = world.sites.filter((s) => Math.hypot(s.x - eye.x, s.z + eye.z) < 30);
    for (let i = 0; i < 512 * amount; i++) {
      const x = eye.x + ((noise(i) * 20 + seconds * wind + 100000) % 20) - 10;
      const z = eye.z + noise(i + 512) * 20 - 10;
      const y = eye.y + ((noise(i + 1024) * 12 + seconds * 13) % 12) * -1 + 9;
      if (shelter(nearby, x, -z) || y < world.ground(x, -z) + 0.35) continue;
      drops.setXYZ(count++, x, y, z);
      drops.setXYZ(count++, x + wind * 0.025, y - 0.32, z);
    }
    rain.setDrawRange(0, count);
    drops.needsUpdate = true;
    count = 0;
    for (const p of particles) {
      if (p.until <= seconds) continue;
      const t = seconds - p.start;
      pose.position.copy(p.origin).addScaledVector(p.velocity, t);
      pose.position.y += p.smoke ? t * 0.4 : -4.9 * t * t;
      pose.scale.setScalar(((p.smoke ? 0.06 : 0.017) * (p.until - seconds)) / (p.until - p.start));
      pose.updateMatrix();
      sprites.setMatrixAt(count, pose.matrix);
      sprites.setColorAt(count++, new T.Color(p.color));
    }
    sprites.count = count;
    sprites.instanceMatrix.needsUpdate = true;
    if (sprites.instanceColor) sprites.instanceColor.needsUpdate = true;
    return count;
  }
  return { fire, update };
}
