import * as T from 'three';
import { noise, shelter } from './lighting-p01.js';

// Wrap a world-space field around the camera. Only drops entering or
// leaving the field move when the camera translates at a fixed time.
function wrap(value, start, size) {
  return value - size * Math.floor((value - start) / size);
}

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
  const acceptsMark = (material) => material?.visible && material.depthWrite && !material.isShaderMaterial;
  const hitMaterial = ({ object, face }) =>
    Array.isArray(object.material) ? object.material[face?.materialIndex] : object.material;
  function fire(seconds) {
    colliders.length = 0;
    scene.updateMatrixWorld();
    scene.traverseVisible((o) => {
      if (
        o.isMesh &&
        !o.isInstancedMesh &&
        !o.isSkinnedMesh &&
        o.geometry !== disc &&
        (Array.isArray(o.material) ? o.material.some(acceptsMark) : acceptsMark(o.material))
      )
        colliders.push(o);
    });
    // The camera is independent of the scene and shots run before render.
    camera.updateWorldMatrix(true, false);
    ray.setFromCamera({ x: 0, y: 0 }, camera);
    ray.far = 65;
    const hit = ray.intersectObjects(colliders, false).find((entry) => acceptsMark(hitMaterial(entry)));
    if (!hit || !hit.face) return;
    const { object, point, face } = hit;
    const normal = face.normal.clone().applyNormalMatrix(new T.Matrix3().getNormalMatrix(object.matrixWorld));
    if (normal.dot(ray.ray.direction) >= 0) return;
    const material = hitMaterial(hit);
    const metal = material.metalness > 0.55 || /metal|steel/i.test(material.name);
    // Reserve a separate ring for damage to permanent metal fixtures.
    const mark = marks[metal ? 48 + (important++ % 16) : regular++ % 48];
    object.add(mark);
    mark.visible = true;
    mark.userData.surface = metal ? 'metal' : 'masonry';
    mark.position.copy(object.worldToLocal(point.clone()));
    mark.quaternion.setFromUnitVectors(forward, face.normal);
    // Bound the tangent disc by the receiver's local extents. Ignore its
    // normal axis, where the projected radius is zero even at the surface.
    if (!object.geometry.boundingBox) object.geometry.computeBoundingBox();
    const bounds = object.geometry.boundingBox;
    let scale = 1 / Math.abs(object.getWorldScale(new T.Vector3()).x);
    for (const axis of ['x', 'y', 'z']) {
      const projection = Math.sqrt(Math.max(0, 1 - face.normal[axis] ** 2));
      if (projection < 1e-6) continue;
      const margin = Math.min(mark.position[axis] - bounds.min[axis], bounds.max[axis] - mark.position[axis]);
      scale = Math.min(scale, Math.max(0, margin) / (projection * disc.parameters.radius));
    }
    mark.scale.setScalar(scale);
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
      const x = wrap(noise(i) * 20 + (seconds % 120) * wind, eye.x - 10, 20);
      const z = wrap(noise(i + 512) * 20, eye.z - 10, 20);
      const y = wrap(noise(i + 1024) * 12 - seconds * 13, eye.y - 3, 12);
      const end = x + wind * 0.025;
      if (
        shelter(nearby, x, -z) ||
        shelter(nearby, end, -z) ||
        y < Math.max(world.ground(x, -z), world.ground(end, -z)) + 0.35
      )
        continue;
      drops.setXYZ(count++, x, y, z);
      drops.setXYZ(count++, end, y - 0.32, z);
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
