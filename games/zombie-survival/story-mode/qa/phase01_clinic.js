// Bundle into pkg and serve alongside the staged campaign GLBs.
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { lighting, prepareMaterial } from '../lighting-p01.js';
import { resolve } from '../resolve-p01.js';

async function replay() {
  const renderer = new T.WebGLRenderer({ preserveDrawingBuffer: true });
  renderer.setSize(640, 360);
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = T.PCFShadowMap;
  document.body.appendChild(renderer.domElement);
  const loader = new GLTFLoader();
  const [{ scene: clinic }, { scene: gun }] = await Promise.all(
    ['clinic', 'rifle-hero'].map((name) => loader.loadAsync(name + '.glb')),
  );
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(64, 16 / 9, 0.06, 480);
  const world = {
    ground: () => 0,
    sites: [{ id: 'I1', room: true, x: 959, y: 0, z: 959, w: 16, d: 12.5 }],
    walls: [],
  };
  clinic.position.set(959, 0, -959);
  scene.add(clinic);
  const sky = lighting(scene, camera, world, false);
  const draw = resolve(renderer, scene, camera, sky.lights, world, false);
  let channels = 0;
  for (const model of [clinic, gun])
    model.traverse((o) => {
      if (!o.isMesh) return;
      o.castShadow = o.receiveShadow = true;
      const m = o.material;
      prepareMaterial(m, model === gun);
      for (const slot of ['map', 'emissiveMap', 'normalMap', 'roughnessMap', 'metalnessMap', 'aoMap']) {
        if (!m[slot]) continue;
        const expected = ['map', 'emissiveMap'].includes(slot) ? T.SRGBColorSpace : T.NoColorSpace;
        if (m[slot].colorSpace !== expected) throw Error(m.name + ' ' + slot);
        channels++;
      }
    });
  const target = new T.WebGLCubeRenderTarget(64);
  const cube = new T.CubeCamera(0.12, 100, target);
  cube.position.set(959, 1.8, -959);
  const results = [];
  const gl = renderer.getContext();
  for (const t of [1181, 154, 874]) {
    for (const z of [949, 953, 958]) {
      camera.position.set(959, 1.85, -z);
      const weather = sky.update(t);
      if (!scene.environment) {
        cube.update(renderer, scene);
        scene.environment = target.texture;
      }
      draw(weather);
      const data = new Uint8Array(640 * 360 * 4);
      gl.readPixels(0, 0, 640, 360, gl.RGBA, gl.UNSIGNED_BYTE, data);
      let sum = 0,
        black = 0,
        white = 0;
      for (let i = 0; i < data.length; i += 4) {
        const v = (data[i] + data[i + 1] + data[i + 2]) / 3;
        sum += v;
        if (v < 1) black++;
        if (v > 254) white++;
      }
      const pixels = data.length / 4;
      if (gl.getError() !== gl.NO_ERROR || sum === 0 || white > pixels * 0.01)
        throw Error('Invalid clinic frame');
      results.push({ t, z, mean: sum / pixels, black: black / pixels, white: white / pixels });
    }
  }
  return { channels, results };
}
window.replay = replay();
