// Evaluate the real skeleton and walk clips. Image decoding is covered by rigs_p05.py.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { animate, dress } from '../body-p05.js';
import { specs } from '../infected-p05.js';
globalThis.self = globalThis;
globalThis.createImageBitmap = async () => ({ width: 1, height: 1 });
const root = '../../../blender/exports/';
const files = fs
  .readdirSync(root)
  .filter((f) => /^p5_inf\d\d_.*\.glb$/.test(f))
  .sort();
assert.equal(files.length, 10);
for (const [i, file] of files.entries()) {
  const raw = fs.readFileSync(root + file);
  const { scene: m, animations } = await new GLTFLoader().parseAsync(
    raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength),
    '',
  );
  dress(m, i);
  const mixer = new T.AnimationMixer(m);
  const clip = animations.find((a) => a.name.endsWith('_Walk'));
  const c = { m, mixer, action: mixer.clipAction(clip).play() };
  const speed = Object.values(specs)[i].speed;
  const w = { x: 0, z: 0, yaw: 0, pose: 'Walk', hp: 1 };
  let worst = 0,
    changes = 0,
    previous;
  for (let t = 0; t < 6000 && changes < 41; t++) {
    w.z += speed / 60;
    m.position.z = -w.z;
    animate(c, w, 1 / 60);
    if (c.plant.bone !== previous) {
      changes++;
      previous = c.plant.bone;
    }
    worst = Math.max(worst, c.plant.bone.getWorldPosition(new T.Vector3()).distanceTo(c.plant.anchor));
  }
  assert.equal(changes, 41);
  assert.ok(worst <= 0.05);
  w.hp = 0;
  for (let t = 0; t < 480; t++) animate(c, w, 1 / 60);
  assert.ok(c.body.asleep);
  console.log(file, changes - 1, 'steps', worst, 'm');
}
