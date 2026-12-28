import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { prepareMaterial } from '../lighting-p01.js';

// Smallest singular value of the world tangent -> texture pixel map.
// Weight by triangle area so bevel tessellation cannot dominate the result.
function density(o) {
  const { geometry: g, material: m } = o;
  const { position, uv } = g.attributes;
  if (!m.map || !uv) return null;
  m.map.updateMatrix();
  let total = 0,
    below = 0,
    min = Infinity;
  for (let i = 0; i < (g.index?.count ?? position.count); i += 3) {
    const ids = [0, 1, 2].map((k) => (g.index ? g.index.getX(i + k) : i + k));
    const [p, a, b] = ids.map((k) =>
      new T.Vector3().fromBufferAttribute(position, k).applyMatrix4(o.matrixWorld),
    );
    const [q, u, v] = ids.map((k) =>
      new T.Vector2()
        .fromBufferAttribute(uv, k)
        .applyMatrix3(m.map.matrix)
        .multiply(new T.Vector2(m.map.image.width, m.map.image.height)),
    );
    a.sub(p);
    b.sub(p);
    u.sub(q);
    v.sub(q);
    const area = a.clone().cross(b).length();
    if (area < 1e-12) continue;
    const s = a.length(),
      t = a.dot(b) / s;
    u.divideScalar(s);
    v.addScaledVector(u, -t).multiplyScalar(s / area);
    const trace = u.lengthSq() + v.lengthSq(),
      det = Math.abs(u.cross(v));
    const largest = Math.sqrt(0.5 * (trace + Math.sqrt(Math.max(0, trace * trace - 4 * det * det))));
    const smallest = largest ? det / largest : 0;
    total += area;
    min = Math.min(min, smallest);
    if (smallest < 1024) below += area;
  }
  return { material: m.name, total, below, min };
}
async function measure() {
  const { scene } = await new GLTFLoader().loadAsync('rifle-hero.glb');
  scene.updateMatrixWorld();
  const meshes = [];
  let untextured = 0;
  scene.traverse((o) => {
    if (!o.isMesh) return;
    prepareMaterial(o.material, true);
    const result = density(o);
    if (result) meshes.push(result);
    else untextured++;
  });
  const area = meshes.reduce((a, m) => a + m.total, 0);
  if (!area) throw Error('No textured triangles');
  if (meshes.some((m) => m.below > 0)) throw Error('Rifle texture density below 1024 texels/m');
  return {
    meshes,
    textured: meshes.length,
    untextured,
    min: Math.min(...meshes.map((m) => m.min)),
    fractionBelow: meshes.reduce((a, m) => a + m.below, 0) / area,
    failed: [...new Set(meshes.filter((m) => m.below).map((m) => m.material))],
  };
}
window.replay = measure();
