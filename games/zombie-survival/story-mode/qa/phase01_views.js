import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { lighting, prepareMaterial } from '../lighting-p01.js';
import { effects } from '../effects-p01.js';
import { resolve } from '../resolve-p01.js';

const views = [
  ['front', 959, 941, 959, 959],
  ['side', 971, 946, 959, 959],
  ['approach', 959, 949, 959, 956],
  ['threshold', 959, 952, 959, 959],
  ['ward', 959, 955, 963, 958],
  ['pan', 959, 955, 964, 958],
];
async function run(low) {
  const renderer = new T.WebGLRenderer({ preserveDrawingBuffer: true });
  renderer.setSize(640, 360);
  renderer.shadowMap.enabled = !low;
  renderer.shadowMap.type = T.PCFShadowMap;
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(64, 16 / 9, 0.06, 480);
  const world = {
    ground: () => 0,
    sites: [{ id: 'I1', room: true, x: 959, y: 0, z: 959, w: 16, d: 12.5 }],
    walls: [],
  };
  const { scene: clinic } = await new GLTFLoader().loadAsync('clinic.glb');
  clinic.position.set(959, 0, -959);
  clinic.traverse((o) => {
    if (!o.isMesh) return;
    o.castShadow = o.receiveShadow = true;
    prepareMaterial(o.material);
    if (low)
      o.material = new T.MeshLambertMaterial({
        color: o.material.color,
        map: o.material.map,
        side: o.material.side,
        transparent: o.material.transparent,
        opacity: o.material.opacity,
        alphaTest: o.material.alphaTest,
      });
  });
  scene.add(clinic);
  const ground = new T.Mesh(new T.PlaneGeometry(160, 160), new T.MeshStandardMaterial({ color: 0x696958 }));
  ground.position.set(959, 0, -959);
  ground.rotation.x = -Math.PI / 2;
  ground.receiveShadow = true;
  scene.add(ground);
  const sky = lighting(scene, camera, world, low),
    fx = effects(scene, camera, world);
  const draw = resolve(renderer, scene, camera, sky.lights, world, low);
  const target = new T.WebGLCubeRenderTarget(128);
  const cube = new T.CubeCamera(0.12, 150, target);
  cube.position.set(959, 12, -941);
  for (const [state, time] of [
    ['day', 100],
    ['rain', 160],
    ['night', 874],
  ]) {
    for (const [view, x, z, tx, tz] of views) {
      camera.position.set(x, 1.85, -z);
      camera.lookAt(tx, 1.65, -tz);
      const weather = sky.update(time);
      fx.update(weather);
      if (!low && !scene.environment) {
        cube.update(renderer, scene);
        scene.environment = target.texture;
      }
      scene.environmentIntensity = 0.22 + weather.day * 0.55;
      draw(weather);
      const gl = renderer.getContext();
      if (gl.getError() !== gl.NO_ERROR) throw Error('GL error');
      await window.capture([low ? 'low' : 'high', state, view].join('-'), renderer.domElement.toDataURL());
    }
  }
  renderer.dispose();
}
window.replay = run(false).then(() => run(true));
