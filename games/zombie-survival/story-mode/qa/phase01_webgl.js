// Bundle with esbuild and run in a WebGL 2 browser.
import * as T from 'three';
import { lighting } from '../lighting-p01.js';
import { resolve } from '../resolve-p01.js';
import { effects } from '../effects-p01.js';

const checks = [];
for (const low of [false, true]) {
  const renderer = new T.WebGLRenderer({ preserveDrawingBuffer: true });
  renderer.setSize(240, 120);
  renderer.shadowMap.enabled = !low;
  renderer.shadowMap.type = T.PCFShadowMap;
  renderer.debug.onShaderError = (gl, program, vertex, fragment) => {
    throw Error(
      [gl.getProgramInfoLog(program), gl.getShaderInfoLog(vertex), gl.getShaderInfoLog(fragment)].join('\n'),
    );
  };
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(64, 2, 0.06, 480);
  camera.position.set(983, 1.7, -970);
  camera.rotation.x = -0.24;
  const world = { ground: () => 0, sites: [], walls: [] };
  const sky = lighting(scene, camera, world, low);
  const fx = effects(scene, camera, world);
  const draw = resolve(renderer, scene, camera, sky.lights, world, low);
  const box = new T.Mesh(new T.BoxGeometry(2, 3, 1), new T.MeshStandardMaterial());
  box.position.set(983, 1.5, -974);
  box.castShadow = box.receiveShadow = true;
  scene.add(box);
  const floor = new T.Mesh(new T.BoxGeometry(40, 0.2, 40), new T.MeshStandardMaterial());
  floor.position.set(983, -0.1, -975);
  floor.receiveShadow = true;
  scene.add(floor);
  const gl = renderer.getContext();
  for (const t of [0, 1, 155, 960, 1180, 1440]) {
    const weather = sky.update(t);
    fx.update(weather);
    draw(weather);
    const pixel = new Uint8Array(4);
    gl.readPixels(120, 60, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
    if (gl.getError() !== gl.NO_ERROR || !pixel[0]) throw Error('Invalid frame ' + t);
    checks.push({ low, t, rgb: [...pixel].slice(0, 3) });
  }
  renderer.dispose();
}
document.body.textContent = JSON.stringify(checks);
