import { clone } from 'three/addons/utils/SkeletonUtils.js';
import * as T from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';

// Dispatch has its own local coordinates and lighting, independent of the valley clock.
export function booth(worker) {
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(64, 2, 0.03, 60);
  scene.background = new T.Color(0x738a91);
  const sun = new T.DirectionalLight(0xffd8a4, 2.2),
    fill = new T.HemisphereLight(0xcbe0ef, 0x695245, 1.6);
  sun.position.set(-4, 4, 1);
  scene.add(sun, fill);
  const deskLamp = new T.PointLight(0xffbf6a, 1.1, 2);
  deskLamp.position.set(-0.85, 1.38, -0.56);
  scene.add(deskLamp);
  function box(x, y, z, w, h, d, c, parent = scene) {
    const o = new T.Mesh(
      new RoundedBoxGeometry(w, h, d, 2, Math.min(0.04, w * 0.28, h * 0.28, d * 0.28)),
      new T.MeshStandardMaterial({ color: c, roughness: 0.46, metalness: c === 0xbb8847 ? 0.38 : 0.12 }),
    );
    o.position.set(x, y, z);
    parent.add(o);
    return o;
  }
  const wall = 0x406263,
    iron = 0x1d3032,
    brass = 0xbb8847,
    cream = 0xeadfbd;
  box(0, -0.05, 0, 5, 0.1, 4, iron);
  box(0, 1.45, -2, 5, 2.9, 0.12, wall);
  box(2.5, 1.45, 0, 0.1, 2.9, 4, wall);
  box(-2.5, 0.48, 0, 0.12, 0.96, 4, wall);
  for (let j = -10; j <= 10; j++) box(-2.5, 1.9, j * 0.2, 0.035, 2, 0.012, iron);
  for (let j = 0; j < 11; j++) box(-2.5, 1 + j * 0.19, 0, 0.035, 0.012, 4, iron);
  const glass = box(-2.51, 1.93, 0, 0.01, 1.94, 4, 0xa0ccd4);
  Object.assign(glass.material, { transparent: true, opacity: 0.26, depthWrite: false });
  // Through the wire glass, the dispatcher can reach only one handle.
  const marek = worker && clone(worker);
  const elbow = marek?.getObjectByName('Forearm_R');
  const rest = elbow?.quaternion.clone();
  if (marek) {
    scene.add(marek);
    box(-4, -0.06, 0, 3, 0.12, 5, iron);
    box(-5, 1.5, 0, 0.12, 3, 5, wall);
    for (const sign of [-1, 1]) {
      box(-4.9, 1.1, sign * 0.54, 0.1, 2.2, 1.04, 0x243939);
      box(-4.81, 1.1, sign * 0.16, 0.1, 0.06, 0.25, brass);
    }
    box(-4.81, 2.34, 0, 0.1, 0.12, 1.2, cream);
  }
  const seam = box(-5.1, 3.23, -0.3, 0.04, 0.05, 3, cream);
  seam.material.emissive.setHex(0xffd599);
  seam.rotation.x = -0.3;
  const roof = new T.Group();
  scene.add(roof);
  const intact = box(0, 0, 0, 5, 0.12, 4, 0x7b7964, roof);
  const panel = new T.Shape([
    new T.Vector2(-2.5, -2), new T.Vector2(-2.5, 2),
    new T.Vector2(2.5, 2), new T.Vector2(2.5, -2),
  ]);
  const tear = new T.Path();
  for (let i = 0; i < 16; i++) {
    const angle = i * Math.PI / 8;
    const r = i % 2 ? 0.18 : 0.31;
    const x = 0.08 + r * Math.cos(angle), y = 1.15 + r * Math.sin(angle);
    if (i === 0) tear.moveTo(x, y);
    else tear.lineTo(x, y);
  }
  tear.closePath();
  panel.holes.push(tear);
  const punctured = new T.Mesh(
    new T.ExtrudeGeometry(panel, { depth: 0.12, bevelEnabled: false }),
    intact.material,
  );
  punctured.rotation.x = -Math.PI / 2;
  punctured.position.y = -0.06;
  roof.add(punctured);
  box(0, 0.735, -0.92, 3.8, 0.09, 1.28, brass);
  box(0, 1.04, -1.38, 3.6, 0.5, 0.23, iron);
  const jack = box(0.74, 1, -1.2, 0.06, 0.06, 0.24, brass);
  for (let j = -8; j <= 8; j++)
    for (let k = 0; k < 3; k++)
      box(j * 0.19, 0.9 + k * 0.13, -1.251, 0.055, 0.05, 0.015, k === 0 ? brass : 0x667266);
  const phones = [];
  for (let j = -1; j <= 1; j++) {
    const x = j * 0.97;
    box(x, 0.86, -0.94, 0.54, 0.16, 0.43, iron);
    const receiver = box(x, 1.02, -0.93, 0.52, 0.09, 0.095, cream);
    for (const end of [-1, 1]) box(0.21 * end, -0.03, 0, 0.13, 0.12, 0.14, cream, receiver);
    const dial = new T.Mesh(
      new T.TorusGeometry(0.076, 0.009, 8, 32),
      new T.MeshStandardMaterial({ color: brass }),
    );
    dial.position.set(x, 0.947, -0.815);
    dial.rotation.x = Math.PI / 2;
    scene.add(dial);
    for (let i = 0; i < 10; i++)
      box(
        x + 0.053 * Math.cos(i * 0.628),
        0.949,
        -0.815 + 0.053 * Math.sin(i * 0.628),
        0.016,
        0.008,
        0.016,
        cream,
      );
    phones.push(receiver);
    const points = [];
    for (let k = 0; k <= 100; k++)
      points.push(
        new T.Vector3(x - 0.24 + 0.035 * Math.sin(k), 0.83 + 0.035 * Math.cos(k), -0.94 + k * 0.004),
      );
    scene.add(
      new T.Mesh(
        new T.TubeGeometry(new T.CatmullRomCurve3(points), 100, 0.009, 5, false),
        new T.MeshStandardMaterial({ color: iron }),
      ),
    );
  }
  box(-0.55, 0.79, -0.54, 0.47, 0.012, 0.36, cream);
  for (let j = 0; j < 7; j++) box(-0.71 + j * 0.042, 0.8, -0.52, 0.009, 0.01, 0.1, iron);
  const lastMark = box(-0.416, 0.8, -0.57, 0.009, 0.01, 0.1, iron);
  // The pencil pivots at its graphite point. Keep fingers and sleeve in
  // world space while Lev writes, then release it onto the desk.
  const pencil = new T.Group(), writingHand = new T.Group();
  scene.add(pencil, writingHand);
  box(0, 0.111, 0, 0.014, 0.196, 0.014, 0xffc464, pencil);
  box(0, 0.007, 0, 0.006, 0.014, 0.006, iron, pencil);
  const skin = 0xb77f5a;
  box(0.059, 0, 0.056, 0.104, 0.057, 0.106, skin, writingHand);
  for (let i = 0; i < 4; i++) {
    box(0.01 + i * 0.019, -0.006 - i * 0.006, 0.001, 0.022, 0.025, 0.065 - i * 0.007,
      skin, writingHand).rotation.z = -0.54;
  }
  box(-0.005, 0.003, 0.032, 0.028, 0.029, 0.065, skin, writingHand).rotation.y = -0.48;
  box(0.19, 0.025, 0.35, 0.133, 0.114, 0.6, 0x465743, writingHand).rotation.y = 0.46;
  box(0.108, 0.005, 0.175, 0.142, 0.12, 0.05, 0x343f32, writingHand).rotation.y = 0.46;
  const eyelet = box(-0.615, 0.8, -0.66, 0.024, 0.02, 0.024, brass);
  const cord = new T.Line(new T.BufferGeometry().setFromPoints(
    Array.from({length: 17}, () => new T.Vector3())), new T.LineBasicMaterial({color: iron}));
  cord.frustumCulled = false;
  scene.add(cord);
  const tip = new T.Vector3();
  const dust = new T.Group();
  const grains = new Float32Array(240);
  for (let i = 0; i < grains.length; i++)
    grains[i] = Math.sin(i * 137.51) * [0.9, 0.48, 0.38][i % 3];
  const cloud = new T.BufferGeometry();
  cloud.setAttribute('position', new T.BufferAttribute(grains, 3));
  const powder = new T.PointsMaterial({
    color: 0xf4dab3, size: 0.012, transparent: true, depthWrite: false,
  });
  dust.add(new T.Points(cloud, powder));
  scene.add(dust);
  const clock = new T.Mesh(
    new T.CylinderGeometry(0.32, 0.32, 0.06, 40),
    new T.MeshStandardMaterial({ color: cream }),
  );
  clock.rotation.x = Math.PI / 2;
  clock.position.set(0.55, 2.07, -1.89);
  scene.add(clock);
  for (let i = 0; i < 12; i++)
    box(
      0.55 + 0.266 * Math.sin((i * Math.PI) / 6),
      2.07 + 0.266 * Math.cos((i * Math.PI) / 6),
      -1.85,
      0.015,
      0.048,
      0.01,
      iron,
    ).rotation.z = (-i * Math.PI) / 6;
  const hand = box(0.55, 2.17, -1.84, 0.018, 0.24, 0.02, iron);
  box(0.48, 2.07, -1.84, 0.16, 0.03, 0.02, iron);
  const arm = box(-0.38, 1.12, -0.45, 0.16, 0.14, 0.7, 0x465743, camera);
  arm.rotation.x = 0.14;
  arm.position.set(-0.34, -0.27, -0.51);
  box(0, 0.02, -0.39, 0.13, 0.12, 0.2, 0xaa7351, arm);
  const chip = box(0, 0.081, -0.36, 0.035, 0.012, 0.04, iron, arm);
  scene.add(camera);
  return (renderer, ticks) => {
    const t = ticks / 60;
    const motion = (start, duration) => Math.min(1, Math.max(0, (t - start) / duration));
    const fold = motion(24, 1);
    intact.visible = t < 24;
    punctured.visible = !intact.visible;
    roof.rotation.z = -fold * 0.22;
    roof.position.y = 2.9 - fold * 0.34;
    sun.intensity = 2.2 + motion(12, 4) * 4 - fold * 5;
    const stroke = motion(1, 0.95), lift = motion(2, 0.4) - motion(4.4, 0.6);
    const release = motion(4, 1), withdraw = motion(5, 1);
    lastMark.scale.z = Math.max(0.001, stroke);
    lastMark.position.z = -0.57 + stroke * 0.05;
    pencil.position.set(-0.416 + motion(2.5, 1.5) * 0.05, 0.805 + lift * 0.05 + release * 0.004,
      -0.57 + stroke * 0.1 + release * 0.047);
    pencil.rotation.z = -0.34 - release * (Math.PI / 2 - 0.34);
    pencil.localToWorld(tip.set(0, 0.065, 0));
    writingHand.position.copy(tip);
    writingHand.position.y += release * 0.049 + withdraw * 0.06;
    writingHand.position.z += withdraw * 1.1;
    writingHand.visible = withdraw < 1;
    pencil.localToWorld(tip.set(0, 0.207, 0));
    const points = cord.geometry.attributes.position;
    for (let i = 0; i < points.count; i++) {
      const u = i / (points.count - 1);
      points.setXYZ(i, eyelet.position.x + u * (tip.x - eyelet.position.x),
        Math.max(0.807, 0.81 + u * (tip.y - 0.81) - u * (1-u) * 0.36),
        eyelet.position.z + u * (tip.z - eyelet.position.z) - 0.06 * Math.sin(Math.PI * u));
    }
    points.needsUpdate = true;
    const fall = motion(24, 5);
    dust.visible = fall > 0 && fall < 1;
    dust.position.set(0.2 * fall, 2.56 - 1.35 * fall, -0.95);
    powder.opacity = 0.72 * Math.sin(Math.PI * fall);
    hand.position.y = 2.17 - motion(18, 0.6) * 1.36;
    hand.position.z = -1.84 + motion(18, 0.6) * 1.2;
    hand.rotation.x = motion(18, 0.6) * 1.55;
    const pinned = motion(24, 0.4) - motion(31, 1);
    arm.position.y = -0.27 - pinned * 0.12;
    arm.rotation.z = -pinned * 0.32 + 0.35 * (motion(31, 1) - motion(36, 2));
    seam.visible = t >= 12 && t < 24;
    seam.scale.z = motion(12, 2);
    if (marek) {
      const rise = motion(38, 3);
      marek.position.set(-4.33, 0, -0.42);
      marek.rotation.set((1-rise) * 1.48, -1.4, 0, 'YXZ');
      const reach = Math.max(0, Math.sin((t - 41) * Math.PI)) * rise;
      if (elbow) elbow.quaternion.copy(rest).multiply(
        new T.Quaternion().setFromAxisAngle(new T.Vector3(1,0,0), -0.5 - reach));
    }
    chip.visible = t >= 32;
    jack.rotation.x = -0.55 * Math.sin(Math.PI * motion(39, 0.35));
    jack.position.z = -1.2 + motion(39, 0.35) * 0.62;
    phones.forEach(
      (o, i) =>
        (o.position.y =
          1.02 + (t > 53 ? 0.012 * Math.sin(t * 38 + i) : 0) + (i === 1 ? motion(58, 2) * 0.33 : 0)),
    );
    const look = motion(10, 5) - motion(27, 4);
    camera.position.set(-0.32 + motion(30, 5) * 0.32, 1.51, 0.25);
    camera.lookAt(
      -0.52 + motion(6, 5) * 0.6,
      0.87 + look * 1.6 + motion(32, 3) * 0.22,
      -0.6 - motion(6, 4) * 0.6,
    );
    const west = motion(12, 2) - motion(16, 2);
    const door = motion(37, 2) - motion(50, 3);
    if (west || door) {
      const focus = west + door;
      camera.lookAt(0.08 - 4.48 * focus, 1.09 + west * 2.14 + door * 0.17,
        -1.2 + focus * 0.92);
    }
    renderer.render(scene, camera);
  };
}
