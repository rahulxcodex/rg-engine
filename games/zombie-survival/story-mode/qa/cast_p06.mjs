import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { Vector3 } from 'three';
import { fitCast } from '../cast-p06.js';

for (const [index, name] of ['inez', 'deni', 'worker'].entries()) {
  const bytes = await readFile(new URL('../pkg/' + name + '.glb', import.meta.url));
  assert.equal(bytes.toString('ascii', 0, 4), 'glTF');
  const { scene } = await new GLTFLoader().parseAsync(Uint8Array.from(bytes).buffer, '');
  const pose = fitCast(scene, index);
  const hand = scene.getObjectByName('Hand_R');
  const bag = hand.children.find((c) => c.isGroup).children[0];
  const offset = () => hand.worldToLocal(bag.getWorldPosition(new Vector3()));
  const rest = offset();
  for (let i = 0; i < 30; i++) {
    pose({ ticks: i * 11, injured: i % 2 === 0 }, i, Math.sin(i));
    scene.getObjectByName('UpperArm_R').rotateX(0.03);
    scene.updateMatrixWorld(true);
    assert.equal(bag.visible, index === 0 && i >= 6);
    assert.ok(offset().distanceTo(rest) < 0.03);
  }
  console.log(name, '30 socket transitions passed');
}
