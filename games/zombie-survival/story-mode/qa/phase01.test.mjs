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
