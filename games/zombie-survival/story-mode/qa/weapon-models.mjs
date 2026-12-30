// Run after build.sh. The Node loader only needs animation data, not browser textures.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { bindRifle, orientWeapon } from '../rifle-animation.js';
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

import {WEAPON_PROFILES} from '../weapon-profiles.js';
const arm = supportArm((await geometry('FPSArms_V1_OliveField')).scene);
for (const {model,icId} of Object.values(WEAPON_PROFILES)) {
  const {scene,animations} = await geometry(model);
  orientWeapon(scene,model);
  assert.ok(animations.some(a=>/_fire$/i.test(a.name)),icId);
  const pose = bindRifle(scene, animations);
  for (const state of [{shot:4},{reload:40,rounds:0},{reload:60,rounds:1},{}]) {
    pose(state);
    seatArm(arm,scene,state.reload ?? 0);
    assert.ok(arm.visible,icId + " missing support arm");
    const bounds = new Box3().setFromObject(scene,true);
    assert.ok(!bounds.isEmpty() && Number.isFinite(bounds.max.y),icId);
    assert.ok(bounds.max.z - bounds.min.z > bounds.max.x - bounds.min.x, icId + " points sideways");
    if (!state.shot && !state.reload) console.log(icId,bounds.min.toArray().map(n=>n.toFixed(2)),bounds.max.toArray().map(n=>n.toFixed(2)));
  }
}
