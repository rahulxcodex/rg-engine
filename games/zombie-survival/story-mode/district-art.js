import * as T from 'three';

import { placements } from './district-layout.js';

export function districtArt(scene, world, load, release = null) {
  const props = placements.flatMap(([id, name, dx, dz]) => {
    const site = world.byId.get(id);
    if (!site) return [];
    const x = site.x + dx, z = site.z + dz;
    const root = new T.Group();
    root.position.set(x, world.ground(x, z) + world.water.depth(x, z), -z);
    scene.add(root);
    return [{ root, name, x, z, owner: `district:${id}:${name}:${x.toFixed(0)},${z.toFixed(0)}`, instance: null }];
  });
  const surfaces = world.water.pools.map(pool => {
    const group = new T.Group();
    scene.add(group);
    group.position.set(pool.x, pool.y, -pool.z);
    const plane = new T.Mesh(new T.PlaneGeometry(pool.width, pool.length),
      new T.MeshStandardMaterial({ color: 0x326b72, transparent: true, opacity: 0.72,
        roughness: 0.25, side: T.DoubleSide, depthWrite: false }));
    plane.rotation.x = -Math.PI / 2;
    group.add(plane);
    const ladder = new T.Group();
    const metal = new T.MeshStandardMaterial({ color: 0xc68a39, metalness: 0.5 });
    function bar(x, y, w, h) {
      const part = new T.Mesh(new T.BoxGeometry(w, h, 0.05), metal);
      part.position.set(x, y, 0);
      ladder.add(part);
    }
    for (const x of [-0.31, 0.31]) bar(x, -0.4, 0.055, 2.5);
    for (let j = 0; j < 8; j++) bar(0, 0.55 - 0.29 * j, 0.62, 0.045);
    ladder.position.set(-pool.width / 2 + 3, 0, 5);
    group.add(ladder);
    const rings = Array.from({ length: 5 }, (_, i) => {
      const ring = new T.Mesh(new T.RingGeometry(0.94, 1, 32),
        new T.MeshBasicMaterial({ color: 0xc1e3db, transparent: true, depthWrite: false }));
      ring.rotation.x = -Math.PI / 2;
      ring.position.set(Math.sin(i * 5) * 4, 0.025, Math.cos(i * 3) * 4);
      group.add(ring);
      return ring;
    });
    return { group, rings, pool };
  });
  const rail = world.byId.get('K4');
  const lever = new T.Group();
  if (rail) {
    lever.position.set(rail.x + 3, world.ground(rail.x + 3, rail.z + 16) + 0.25, -rail.z - 16);
    const handle = new T.Mesh(new T.CylinderGeometry(0.035, 0.04, 1),
      new T.MeshStandardMaterial({ color: 0x383f41 }));
    handle.position.y = 0.5;
    const grip = new T.Mesh(new T.SphereGeometry(0.105), new T.MeshStandardMaterial({ color: 0xe1a532 }));
    grip.position.y = 1;
    lever.add(handle, grip);
    scene.add(lever);
  }
  return (p, seconds, state) => {
    const siding = state.world_deltas?.entries?.['K4.points']?.Interactable?.state_code;
    lever.rotation.z = siding ? 0.63 : -0.63;
    for (const { group, rings, pool } of surfaces) {
      group.visible = Math.hypot(p.x - pool.x, p.z - pool.z) < 160;
      if (!group.visible) continue;
      rings.forEach((ring, i) => {
        const phase = (seconds * 0.4 + i * 0.214) % 1;
        ring.scale.setScalar(0.08 + phase);
        ring.material.opacity = 0.48 * (1 - phase);
      });
    }
    for (const prop of props) {
      const { root, name, x, z, owner } = prop;
      const dist = Math.hypot(p.x - x, p.z - z);
      root.visible = dist < 150;
      if (!root.visible) {
        if (prop.requested && dist > 180) {
          if (prop.instance) {
            root.remove(prop.instance);
            prop.instance = null;
          }
          prop.requested = false;
          release?.('p6_art21_' + name, owner);
        }
        continue;
      }
      if (name === 'rowable_skiff')
        root.rotation.z = p.local?.event === 'L1_beached_row' ? 0.04 * Math.sin(seconds * 5) : 0;
      if (prop.requested) continue;
      prop.requested = true;
      Promise.resolve(load('p6_art21_' + name, { x, z, owner }))
        .then((model) => {
          if (!model || !prop.requested) return;
          const instance = model.clone();
          const bounds = new T.Box3().setFromObject(instance);
          const centre = bounds.getCenter(new T.Vector3());
          instance.position.set(-centre.x, -bounds.min.y, -centre.z);
          prop.instance = instance;
          root.add(instance);
        })
        .catch((error) => {
          prop.requested = false;
          console.warn('District model unavailable', name, error);
        });
    }
  };
}
