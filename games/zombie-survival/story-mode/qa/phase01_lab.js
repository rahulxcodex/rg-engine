// Isolate the depth resolve from lighting with two unlit matte surfaces.
import * as T from 'three';
import { resolve } from '../resolve-p01.js';

function lab(width, height) {
  const renderer = new T.WebGLRenderer({ preserveDrawingBuffer: true });
  renderer.setSize(width, height);
  const camera = new T.PerspectiveCamera(64, width / height, 0.06, 480);
  const scene = new T.Scene();
  const draw = resolve(renderer, scene, camera, [new T.DirectionalLight()], { ground: () => 0 }, false);
  const gl = renderer.getContext();
  function read(seconds, x, y, w, h) {
    draw({ seconds, day: 1 });
    const pixels = new Uint8Array(w * h * 4);
    gl.readPixels(x, y, w, h, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    if (gl.getError()) throw Error('WebGL readback');
    return pixels;
  }
  function plane(size, color, x, y, z) {
    const mesh = new T.Mesh(new T.PlaneGeometry(size, size), new T.MeshBasicMaterial({ color }));
    mesh.position.set(x, y, z);
    scene.add(mesh);
    return mesh;
  }
  return { camera, read, plane, renderer, scene };
}
function edge() {
  const { camera, read, plane, renderer } = lab(1920, 1080);
  camera.position.set(959, 2, -950);
  plane(30, 0xbcbcbc, 959, 2, -956);
  plane(10, 0x424242, 954, 2, -953);
  const row = read(0, 0, 540, 1920, 1);
  const left = row[200 * 4],
    right = row[1700 * 4];
  if (right - left < 40) throw Error('Missing test edge');
  let spread = 0,
    halo = 0;
  for (let x = 0; x < 1920; x++) {
    const expected = x < 960 ? left : right;
    const diff = Math.abs(row[4 * x] - expected) / expected;
    const distance = x < 960 ? 960 - x : x - 959;
    if (distance > 2) spread = Math.max(spread, diff);
    if (diff > 0.05) halo = Math.max(halo, distance);
  }
  renderer.dispose();
  if (spread > 0.05 || halo > 2) throw Error(JSON.stringify({ spread, halo }));
  return { left, right, spread, halo };
}
function water() {
  const { camera, read, plane, renderer } = lab(320, 180);
  const floor = plane(40, 0x8b785b, 983, 0, -975);
  floor.rotation.x = -Math.PI / 2;
  camera.rotation.x = -Math.PI / 2;
  const result = [];
  for (const speed of [1.5, 4, 10]) {
    let frames = 0,
      minimum = 255,
      maximum = 0;
    for (let x = -4.5; x <= 4.5; x += speed / 10) {
      camera.position.set(983 + x, 1.65, -975);
      const pixel = read(frames / 10, 160, 90, 1, 1);
      minimum = Math.min(minimum, pixel[0]);
      maximum = Math.max(maximum, pixel[0]);
      frames++;
    }
    if (minimum < 1 || maximum - minimum < 5) throw Error('Missing water transition');
    result.push({ speed, frames, minimum, maximum });
  }
  renderer.dispose();
  return result;
}
document.body.textContent = JSON.stringify({ edge: edge(), water: water() });
