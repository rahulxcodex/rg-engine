import * as T from "three";

/**
 * Lightweight combat & atmospheric FX: muzzle flash light, bullet tracers,
 * impact spark bursts, and drifting ambient dust/pollen motes.
 */
export function createFX(scene) {
  const muzzleLight = new T.PointLight(0xffb866, 0, 14, 2.0);
  scene.add(muzzleLight);
  let muzzleTimer = 0;

  const tracers = [];
  const sparks = [];
  const sparkGeo = new T.BoxGeometry(0.06, 0.06, 0.06);
  const sparkMat = new T.MeshBasicMaterial({ color: 0xffd28a });
  const bloodMat = new T.MeshBasicMaterial({ color: 0x7d1c16 });

  // Ambient dust/pollen motes floating near camera
  const MOTE_COUNT = 220;
  const moteGeo = new T.BufferGeometry();
  const motePos = new Float32Array(MOTE_COUNT * 3);
  const moteSeeds = new Float32Array(MOTE_COUNT * 3);
  for (let i = 0; i < MOTE_COUNT; i++) {
    moteSeeds[i * 3 + 0] = (Math.random() - 0.5) * 32;
    moteSeeds[i * 3 + 1] = Math.random() * 6 + 0.3;
    moteSeeds[i * 3 + 2] = (Math.random() - 0.5) * 32;
  }
  moteGeo.setAttribute("position", new T.BufferAttribute(motePos, 3));
  const moteCanvas = document.createElement("canvas");
  moteCanvas.width = moteCanvas.height = 32;
  const mctx = moteCanvas.getContext("2d");
  const mg = mctx.createRadialGradient(16, 16, 1, 16, 16, 15);
  mg.addColorStop(0, "rgba(255,250,235,1)");
  mg.addColorStop(0.5, "rgba(255,250,235,0.45)");
  mg.addColorStop(1, "rgba(255,250,235,0)");
  mctx.fillStyle = mg;
  mctx.fillRect(0, 0, 32, 32);
  const moteTex = new T.CanvasTexture(moteCanvas);
  const moteMat = new T.PointsMaterial({
    map: moteTex,
    color: 0xe6e0cf,
    size: 0.085,
    transparent: true,
    opacity: 0.28,
    depthWrite: false,
  });
  const motes = new T.Points(moteGeo, moteMat);
  motes.frustumCulled = false;
  scene.add(motes);

  let reducedFlash = false;
  let enabled = true;
  let time = 0;

  function fireShot(origin, direction, hitPoint = null, isEnemy = false) {
    if (!enabled) return;
    if (!reducedFlash) {
      muzzleLight.position.copy(origin).addScaledVector(direction, 0.55);
      muzzleLight.intensity = 16;
      muzzleTimer = 0.055;
    }
    const end = hitPoint || origin.clone().addScaledVector(direction, 65);
    const geo = new T.BufferGeometry().setFromPoints([origin.clone(), end.clone()]);
    const mat = new T.LineBasicMaterial({
      color: 0xffe29a,
      transparent: true,
      opacity: 0.78,
    });
    const line = new T.Line(geo, mat);
    scene.add(line);
    tracers.push({ line, life: 0.065 });

    if (hitPoint) {
      for (let i = 0; i < 6; i++) {
        const m = new T.Mesh(sparkGeo, isEnemy ? bloodMat : sparkMat);
        m.position.copy(hitPoint);
        scene.add(m);
        sparks.push({
          mesh: m,
          vel: new T.Vector3(
            (Math.random() - 0.5) * 4.5,
            Math.random() * 3.5 + 1.0,
            (Math.random() - 0.5) * 4.5,
          ),
          life: 0.35,
        });
      }
    }
  }

  function update(dt, camPos, fogAmount = 0) {
    time += dt;
    if (muzzleTimer > 0) {
      muzzleTimer -= dt;
      muzzleLight.intensity = Math.max(0, (muzzleTimer / 0.055) * 16);
    } else {
      muzzleLight.intensity = 0;
    }

    for (let i = tracers.length - 1; i >= 0; i--) {
      const t = tracers[i];
      t.life -= dt;
      if (t.life <= 0) {
        scene.remove(t.line);
        t.line.geometry.dispose();
        t.line.material.dispose();
        tracers.splice(i, 1);
      } else {
        t.line.material.opacity = t.life / 0.065;
      }
    }

    for (let i = sparks.length - 1; i >= 0; i--) {
      const s = sparks[i];
      s.life -= dt;
      if (s.life <= 0) {
        scene.remove(s.mesh);
        sparks.splice(i, 1);
      } else {
        s.vel.y -= 9.8 * dt;
        s.mesh.position.addScaledVector(s.vel, dt);
        s.mesh.scale.setScalar(s.life / 0.35);
      }
    }

    motes.visible = enabled;
    if (enabled) {
      moteMat.opacity = Math.min(0.45, 0.22 + fogAmount * 0.25);
      const arr = moteGeo.attributes.position.array;
      for (let i = 0; i < MOTE_COUNT; i++) {
        arr[i * 3 + 0] = camPos.x + moteSeeds[i * 3 + 0] + Math.sin(time * 0.3 + i) * 0.7;
        arr[i * 3 + 1] = camPos.y - 2.0 + moteSeeds[i * 3 + 1] + Math.cos(time * 0.24 + i * 1.7) * 0.4;
        arr[i * 3 + 2] = camPos.z + moteSeeds[i * 3 + 2] + Math.cos(time * 0.27 + i * 0.9) * 0.7;
      }
      moteGeo.attributes.position.needsUpdate = true;
    }
  }

  return {
    fireShot,
    update,
    setReducedFlash: (v) => { reducedFlash = !!v; },
    setEnabled: (v) => { enabled = !!v; },
  };
}
