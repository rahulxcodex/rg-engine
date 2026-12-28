import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { accumulate, climate, bakeRoom, prepareMaterial, shelter } from '../lighting-p01.js';
import { effects } from '../effects-p01.js';

test('solar cycle wraps and changes smoothly every minute', () => {
  let prev = climate(0);
  for (let i = 1; i <= 1440; i++) {
    const next = climate(i);
    assert.ok(prev.sun.angleTo(next.sun) < Math.PI / 90);
    assert.ok(Math.abs(next.day - prev.day) / (0.52 + prev.day) < 0.1);
    prev = next;
  }
  assert.ok(prev.sun.distanceTo(climate(0).sun) < 1e-9);
});
test('seeded storms respect shelter and dry gradually', () => {
  const sites = [{ x: 0, z: 0, w: 10, d: 8 }];
  for (let i = 0; i < 10; i++) {
    const time = 160 + 360 * i;
    const w = climate(time);
    assert.deepEqual(w, climate(time));
    assert.ok(w.rain > 0.5);
    const wet = accumulate(0, w.rain, 60);
    assert.ok(accumulate(wet, 0, 1) > 0.98 * wet);
    assert.equal(shelter(sites, 1, 2), sites[0]);
    assert.equal(shelter(sites, 6, 2), undefined);
  }
});
test('sealed room rejects bright probes through partition', () => {
  const site = { w: 8, d: 8, x: 0, z: 0 };
  const sample = bakeRoom(
    site,
    [
      { x: 0, z: 0, w: 0.2, d: 8 },
      { x: -4, z: 0, w: 0.2, d: 8 },
      ...[-4, 4].map((z) => ({ x: -2, z, w: 4, d: 0.2 })),
    ],
    false,
  );
  assert.ok(sample(-0.2, 0) < 0.101);
  assert.ok(sample(0.2, 0) > 0.4);
});
test('hero channel semantics and mip filtering', () => {
  const m = new T.MeshStandardMaterial({
    map: new T.Texture(),
    roughnessMap: new T.Texture(),
    normalMap: new T.Texture(),
  });
  prepareMaterial(m, true);
  assert.equal(m.map.colorSpace, T.SRGBColorSpace);
  for (const tex of [m.roughnessMap, m.normalMap]) assert.equal(tex.colorSpace, T.NoColorSpace);
  assert.equal(m.map.minFilter, T.LinearMipmapLinearFilter);
  assert.equal(m.map.anisotropy, 8);
});
test('100 impacts recycle particles and retain correctly oriented marks', () => {
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera();
  const wall = new T.Mesh(new T.BoxGeometry(4, 4, 0.2), new T.MeshStandardMaterial());
  wall.position.z = -2;
  scene.add(wall);
  const fx = effects(scene, camera, { sites: [], ground: () => 0 });
  for (let i = 0; i < 100; i++) fx.fire(1);
  assert.equal(fx.update(climate(1)), 128);
  assert.equal(fx.update(climate(2)), 0);
  assert.equal(wall.children.length, 48);
  assert.ok(wall.children.every((m) => m.position.z > 0 && m.quaternion.w === 1));
});

test('important metal marks survive a scene rebuild in the same session', () => {
  const data = new Map();
  const original = Object.getOwnPropertyDescriptor(globalThis, 'sessionStorage');
  Object.defineProperty(globalThis, 'sessionStorage', {
    configurable: true,
    value: {
      getItem: (k) => data.get(k),
      setItem: (k, v) => data.set(k, v),
    },
  });
  try {
    function build() {
      const scene = new T.Scene(),
        camera = new T.PerspectiveCamera();
      const wall = new T.Mesh(new T.BoxGeometry(4, 4, 0.2), new T.MeshStandardMaterial({ metalness: 1 }));
      wall.position.z = -2;
      wall.userData.damageSite = 'clinic';
      scene.add(wall);
      return { wall, fx: effects(scene, camera, { sites: [], ground: () => 0 }) };
    }
    const first = build();
    first.fx.fire(1);
    const second = build();
    assert.equal(second.wall.children.length, 1);
    assert.ok(second.wall.children[0].position.equals(first.wall.children[0].position));
  } finally {
    if (original) Object.defineProperty(globalThis, 'sessionStorage', original);
    else delete globalThis.sessionStorage;
  }
});

test('shadow directions match the active celestial body every game minute', async () => {
  const { lighting } = await import('../lighting-p01.js');
  for (const low of [false, true]) {
    const scene = new T.Scene(),
      camera = new T.PerspectiveCamera(64, 16 / 9, 0.06, 480);
    camera.position.set(959, 1.85, -949);
    const sky = lighting(scene, camera, { sites: [] }, low);
    let worst = 0;
    for (let i = 0; i < 1440; i++) {
      const { sun } = sky.update(i);
      if (sun.y < 0) sun.negate();
      for (const light of sky.lights) {
        const actual = light.position.clone().sub(light.target.position);
        worst = Math.max(worst, (actual.angleTo(sun) * 180) / Math.PI);
      }
    }
    assert.ok(worst <= 2, 'bearing error ' + worst);
  }
});

test('rain segments stay outside roof footprints and remain in world space during camera motion', () => {
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera();
  camera.position.set(959, 1.85, -952);
  const sites = [{ x: 959, z: 959, w: 16, d: 12.5 }];
  const fx = effects(scene, camera, { sites, ground: () => 0 });
  const rain = scene.children.find((o) => o.isLineSegments).geometry;
  let leaks = 0;
  for (let storm = 0; storm < 10; storm++) {
    for (let f = 0; f < 60; f++) {
      fx.update(climate(160 + 360 * storm + f / 60));
      const pos = rain.attributes.position;
      for (let i = 0; i < rain.drawRange.count; i++) if (shelter(sites, pos.getX(i), -pos.getZ(i))) leaks++;
    }
  }
  assert.equal(leaks, 0);
  fx.update(climate(160));
  const pos = rain.attributes.position;
  const xs = new Set(Array.from({ length: rain.drawRange.count }, (_, i) => pos.getX(i)));
  camera.position.x += 0.1;
  fx.update(climate(160));
  let stable = 0;
  for (let i = 0; i < rain.drawRange.count; i++) if (xs.has(pos.getX(i))) stable++;
  assert.ok(stable > rain.drawRange.count * 0.95);
});

test('100 oblique corner shots keep the full mark on the struck face', () => {
  const camera = new T.PerspectiveCamera(),
    scene = new T.Scene();
  const wall = new T.Mesh(new T.BoxGeometry(2, 2, 0.2), new T.MeshStandardMaterial({ side: T.DoubleSide }));
  scene.add(wall);
  const fx = effects(scene, camera, { sites: [], ground: () => 0 });
  let correct = 0;
  for (let i = 0; i < 100; i++) {
    const offset = 0.001 + (i % 25) * 0.0015;
    const target = new T.Vector3((i & 1 ? 1 : -1) * (1 - offset), (i & 2 ? 1 : -1) * (1 - offset), 0.1);
    camera.position.set(0.1, 0.2, 2);
    camera.lookAt(target);
    camera.updateMatrixWorld();
    fx.fire(i);
    const mark = wall.children.at(-1);
    assert.ok(mark.position.distanceTo(target) < 1e-5);
    mark.updateMatrix();
    const vertices = mark.geometry.attributes.position;
    let contained = true;
    for (let j = 0; j < vertices.count; j++) {
      const v = new T.Vector3().fromBufferAttribute(vertices, j).applyMatrix4(mark.matrix);
      if (Math.abs(v.x) > 1.000001 || Math.abs(v.y) > 1.000001 || Math.abs(v.z - 0.1) > 0.00001)
        contained = false;
    }
    if (contained && mark.quaternion.w === 1) correct++;
  }
  assert.equal(correct, 100);
});

test('shadow cascades refit when the camera zooms and return to the original fit', async () => {
  const { lighting } = await import('../lighting-p01.js');
  const camera = new T.PerspectiveCamera(64, 16 / 9, 0.06, 480);
  const sky = lighting(new T.Scene(), camera, { sites: [] }, false);
  const widths = [64, 40, 64].map((fov) => {
    camera.fov = fov;
    camera.updateProjectionMatrix();
    sky.update(100);
    return sky.lights[0].shadow.camera.right;
  });
  assert.ok(widths[1] < widths[0]);
  assert.equal(widths[2], widths[0]);
});

test('shots use the current camera pose before the next render', () => {
  const scene = new T.Scene();
  const camera = new T.PerspectiveCamera();
  const wall = new T.Mesh(new T.BoxGeometry(2, 2, 0.2), new T.MeshStandardMaterial());
  wall.position.set(5, 0, -2);
  scene.add(wall);
  const fx = effects(scene, camera, { sites: [], ground: () => 0 });
  camera.position.x = 5;
  fx.fire(1);
  assert.equal(wall.children.length, 1);
});

test('multi-material impacts use the struck face and ignore invisible surfaces', () => {
  const scene = new T.Scene();
  const materials = Array.from({ length: 6 }, () => new T.MeshStandardMaterial());
  materials[4].metalness = 1;
  const wall = new T.Mesh(new T.BoxGeometry(3, 3, 0.2), materials);
  wall.position.z = -2;
  scene.add(wall);
  const fx = effects(scene, new T.PerspectiveCamera(), { sites: [], ground: () => 0 });
  fx.fire(1);
  assert.equal(wall.children[0].userData.surface, 'metal');
  materials[4].visible = false;
  fx.fire(2);
  assert.equal(wall.children.length, 1);
});
