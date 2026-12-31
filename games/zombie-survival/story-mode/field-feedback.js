import * as T from 'three';

// Reuse the same spark buffer, soft smoke sprites and light for each collision.
export function collisionEffects(scene) {
  const root = new T.Group();
  scene.add(root);
  const geometry = new T.BufferGeometry();
  const points = new T.BufferAttribute(new Float32Array(48 * 3), 3);
  geometry.setAttribute('position', points);
  const sparks = new T.Points(
    geometry,
    new T.PointsMaterial({
      color: 0xffbd55,
      size: 0.07,
      transparent: true,
      depthWrite: false,
      blending: T.AdditiveBlending,
    }),
  );
  sparks.frustumCulled = false;
  const light = new T.PointLight(0xff852a, 0, 9);
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 96;
  const ctx = canvas.getContext('2d');
  const gradient = ctx.createRadialGradient(48, 48, 0, 48, 48, 48);
  gradient.addColorStop(0, '#fff');
  gradient.addColorStop(0.45, 'rgba(255,255,255,.65)');
  gradient.addColorStop(1, 'rgba(255,255,255,0)');
  ctx.fillStyle = gradient;
  ctx.fillRect(0, 0, 96, 96);
  const map = new T.CanvasTexture(canvas);
  const plume = Array.from(
    { length: 12 },
    () => new T.Sprite(new T.SpriteMaterial({ map, depthWrite: false })),
  );
  root.add(light, sparks, ...plume);
  return (event, tick) => {
    const t = (tick - event?.tick) / 60;
    root.visible = t >= 0 && t < (event?.blast ? 4 : 0.8);
    if (!root.visible) return;
    root.position.set(
      event.x + 1.6 * Math.sin(event.yaw),
      event.y + 0.85,
      -event.z - 1.6 * Math.cos(event.yaw),
    );
    const burst = event.blast;
    light.intensity = (burst ? 95 : 5) * Math.exp(-t * 7);
    sparks.material.opacity = Math.max(0, 1 - t * 1.6);
    geometry.setDrawRange(0, burst ? 48 : 16);
    for (let i = 0; i < points.count; i++) {
      const r = t * (1 + (i % 6)),
        a = i * 2.4;
      points.setXYZ(i, r * Math.cos(a), Math.max(-0.77, t * (1 + (i % 7) - 6 * t)), r * Math.sin(a));
    }
    points.needsUpdate = true;
    plume.forEach((sprite, i) => {
      const age = t - i * 0.075;
      sprite.visible = burst && age >= 0;
      if (!sprite.visible) return;
      const r = 0.24 + age * 0.68;
      sprite.position.set(r * Math.cos(i * 4) + age * 0.48, age * 1.55, r * Math.sin(i * 4));
      sprite.scale.setScalar(0.65 + Math.sqrt(age) * 2.4);
      sprite.material.color.setHex(t < 0.16 ? 0xfff5ab : t < 0.36 ? 0xff821e : 0x393737);
      sprite.material.opacity = Math.max(0, 1 - t / 4) * 0.86;
    });
  };
}

export function treatmentProp(scene, medicalCase) {
  const kit = new T.Group(),
    plate = new T.Group(),
    bottle = new T.Group();
  const props = { IC02: kit, IC03: plate, IC04: bottle };
  scene.add(kit, plate, bottle);
  const model = medicalCase.clone();
  const bounds = new T.Box3().setFromObject(model);
  const size = bounds.getSize(new T.Vector3());
  const scale = 0.17 / Math.max(size.x, size.y, size.z);
  model.scale.multiplyScalar(scale);
  model.position.copy(bounds.getCenter(new T.Vector3())).multiplyScalar(-scale);
  kit.add(model);
  function part(group, geometry, y, color, metalness = 0.16) {
    const mesh = new T.Mesh(geometry, new T.MeshStandardMaterial({ color, metalness, roughness: 0.52 }));
    mesh.position.y = y;
    group.add(mesh);
    return mesh;
  }
  part(plate, new T.BoxGeometry(0.17, 0.21, 0.018), 0, 0x323c40, 0.42);
  for (const y of [-0.074, 0.074]) part(plate, new T.BoxGeometry(0.174, 0.018, 0.021), y, 0x646954);
  part(bottle, new T.CylinderGeometry(0.032, 0.03, 0.135, 20), 0, 0x42696d, 0.55);
  part(bottle, new T.CylinderGeometry(0.016, 0.032, 0.023, 20), 0.079, 0x42696d, 0.55);
  part(bottle, new T.CylinderGeometry(0.018, 0.018, 0.02, 20), 0.1, 0xd48035);
  part(bottle, new T.CylinderGeometry(0.033, 0.032, 0.046, 20), 0, 0xe2d4a5);
  return (id, use, tick) => {
    for (const prop of Object.values(props)) prop.visible = false;
    if (!use) return;
    const prop = props[id];
    prop.visible = true;
    const drink = prop === bottle ? use : 0;
    prop.position.set(
      -0.095 + 0.055 * drink,
      -0.36 + 0.246 * use + 0.06 * drink + 0.006 * Math.sin(tick * 0.36),
      -0.34 + 0.17 * drink,
    );
    prop.rotation.set(0.32 * use + 1.12 * drink, 0.25, -0.17 + 0.1 * Math.sin(tick * 0.23));
  };
}
