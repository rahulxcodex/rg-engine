// Run after build.sh. The Node loader only needs animation data, not browser textures.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { bindRifle } from '../rifle-animation.js';
import { Box3 } from 'three';
import { supportArm, seatArm } from '../support-arm.js';

async function geometry(file) {
  const data = readFileSync(new URL('../pkg/' + file + '.glb', import.meta.url));
  const end = 20 + data.readUInt32LE(12);
  const doc = JSON.parse(data.subarray(20, end));
  for (const mesh of doc.meshes) for (const primitive of mesh.primitives) delete primitive.material;
  delete doc.images;
  delete doc.textures;
  delete doc.materials;
  data.fill(32, 20, end);
  data.write(JSON.stringify(doc), 20);
  return new GLTFLoader().parseAsync(
    data.buffer.slice(data.byteOffset, data.byteOffset + data.length), '',
  );
}

const arm = supportArm((await geometry('FPSArms_V1_OliveField')).scene);
const sleeves = arm.children.filter(o => o.name === 'Sleeve');
assert.ok(sleeves.length);
for (const sleeve of sleeves) sleeve.geometry.computeBoundingBox();
for (const file of ['rifle', 'rifle-hero']) {
  const { scene, animations } = await geometry(file);
  const pose = bindRifle(scene, animations);
  const hull = new Box3().setFromObject(scene, true);
  let gap = Infinity;
  for (const [state, names] of [
    [{ shot: 6 }, ['Bolt', 'Trigger']],
    [{ reload: 96, rounds: 0 }, ['Bolt', 'Magazine']],
    [{ reload: 96, rounds: 2 }, ['Magazine']],
  ]) {
    const key = state.shot ? 'shot' : 'reload';
    const parts = names.map(name => scene.getObjectByName(name));
    const samples = parts.map(() => new Set());
    for (; state[key] > 0; state[key]--) {
      pose(state);
      seatArm(arm, scene, state.reload ?? 0);
      arm.updateMatrixWorld(true);
      const current = new Box3().setFromObject(scene, true);
      for (const sleeve of sleeves) {
        const bounds = sleeve.geometry.boundingBox;
        const max = bounds.clone().applyMatrix4(sleeve.matrixWorld).max.x;
        gap = Math.min(gap, Math.min(hull.min.x, current.min.x) - max);
      }
      parts.forEach((part, index) => {
        part.updateMatrix();
        samples[index].add(part.matrix.toArray().join(','));
      });
    }
    samples.forEach((set, i) => assert.ok(set.size > 1, file + ' static ' + names[i]));
    pose({});
  }
  assert.ok(gap > 0.005, 'insufficient sleeve clearance ' + gap);
  console.log(file, gap, 'm sleeve clearance, fire and both reloads passed');
}
