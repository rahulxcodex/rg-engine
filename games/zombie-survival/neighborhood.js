

/**
 * Instanced procedural Karst Valley neighborhood & distant settlement infill.
 * Reuses existing concrete/wood textures with instanced geometry to populate every
 * district with neighboring cottages, sheds, garages, fences, barriers, crates, and
 * distant village silhouettes across the 8x6 km valley while keeping all 531 original
 * world.objects intact for 100% save compatibility.
 */
export function buildNeighborhood(T, scene, world, field, textures) {
  const walls = [];
  const roofs = [];
  let shedCount = 0;
  const crates = [];
  const barriers = [];
  const posts = [];
  const colliders = [];

  const allAnchors = world.objects.filter((o) =>
    ["anchors", "homes", "vehicles", "extra_structures"].includes(o.role),
  );

  // Fast spatial lookup so village infill never overlaps original buildings, roads, or water
  const isClear = (x, z, pad = 11) => {
    if (x < 80 || x > 7920 || z < 80 || z > 5920) return false;
    const h = field.height(x, z);
    if (field.exclude?.(x, z, pad)) return false;
    if (x > 6020 && z < 2050 && h < 0.8) return false;
    if (z > 4400 && field.lakeDist?.(x, z) < 1.09) return false;
    if (field.sump && Math.hypot((x - field.sump.cx) / field.sump.rx, (z - field.sump.cy) / field.sump.ry) < 1.25) return false;
    if (field.routeDistance(x, z) < pad * 0.62) return false;
    const n = field.normalAt(x, z, 2.0);
    if (n[1] < 0.88) return false;
    for (let i = 0; i < allAnchors.length; i++) {
      const o = allAnchors[i];
      const minR = o.role === "anchors" ? 26 : o.role === "homes" ? 18 : 9;
      if (Math.hypot(o.x - x, o.z - z) < minR + pad * 0.4) return false;
    }
    return true;
  };

  let seed = 42071;
  const rand = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296);

  const dummy = new T.Object3D();
  const cTmp = new T.Color();
  const wallPalette = [
    0x8b8679, 0x9b9282, 0x767c7e, 0x8f7e6c, 0x6f7568, 0xa29d91, 0x7a6d62, 0x687278,
  ];
  const roofPalette = [
    0x3a322d, 0x4b352d, 0x2f373a, 0x523b31, 0x3b4042, 0x4a4236,
  ];

  const panels = [];
  function shell(x, z, yaw, w, d, height, color, shed = false) {
    const c = Math.cos(yaw), s = Math.sin(yaw);
    const half = d / 2;
    // Local +Z faces the entrance. Map north is negative Three.js Z.
    const dx = x + s * half, dz = z - c * half;
    const approach = field.height(dx, dz);
    let low = approach, high = approach;
    for (const u of [-w/2, 0, w/2]) {
      for (const v of [-half, 0, half]) {
        const y = field.height(x+c*u+s*v, z+s*u-c*v);
        low = Math.min(low, y);
        high = Math.max(high, y);
      }
    }
    // Keep the sill within a single step and the foundation buried at every corner.
    if (high - approach > 0.48 || high - low > 1.45) return null;
    const floor = high + 0.08;
    const building = { x, z, c, s, dx, dz, w, d, floor, open: false, parts: [] };
    colliders.push(building);
    function part(u, y, v, width, h, depth, door = false) {
      dummy.position.set(x + c*u + s*v, floor + y, -z - s*u + c*v);
      dummy.rotation.set(0, yaw, 0);
      dummy.scale.set(width, h, depth);
      dummy.updateMatrix();
      const box = new T.Box3(
        new T.Vector3(u-width/2, floor+y-h/2, v-depth/2),
        new T.Vector3(u+width/2, floor+y+h/2, v+depth/2),
      );
      building.parts.push({ box, door });
      if (door) panels.push({ m: dummy.matrix.clone(), building });
      else walls.push({ m: dummy.matrix.clone(), c: color });
    }
    part(0, -0.8, 0, w, 1.6, d);
    part(0, height/2, -half+0.1, w, height, 0.2);
    const flank = w/2 - 0.9;
    for (const sign of [-1, 1]) {
      part(sign*(w/2-0.1), height/2, 0, 0.2, height, d-0.4);
      part(sign*(0.9+flank/2), height/2, half-0.1, flank, height, 0.2);
    }
    part(0, (height+2.3)/2, half-0.1, 1.8, height-2.3, 0.2);
    part(0, 1.15, half, 1.8, 2.3, 0.12, true);
    if (shed) part(0, height+0.08, 0, w+0.4, 0.16, d+0.4);
    else part(0, height, 0, w, 0.1, d);
    return floor;
  }

  // Populate cohesive settlement clusters around every district hub (A1..L2) + homes
  const hubs = world.sites;
  const placed = [];
  for (const s of hubs) {
    const isMajor = ["I1", "I2", "F1", "G1", "H1", "J1", "K2", "A1", "B2", "C1", "D1", "E3", "L2"].includes(s.id);
    const houseTargets = world.compact ? (isMajor ? 6 : 3) : (isMajor ? 11 : 5);
    const shedTargets = world.compact ? 2 : (isMajor ? 8 : 4);
    const radiusMax = isMajor ? 210 : 145;

    // 1. Neighboring cottages & gabled village houses around each hub
    let added = 0;
    for (let tries = 0; tries < houseTargets * 14 && added < houseTargets; tries++) {
      const ang = rand() * Math.PI * 2;
      const dist = 34 + rand() * (radiusMax - 34);
      const x = s.east_m + Math.cos(ang) * dist;
      const z = s.north_m + Math.sin(ang) * dist;
      if (!isClear(x, z, 15)) continue;
      if (placed.some((p) => Math.hypot(p.x - x, p.z - z) < p.r + 12)) continue;
      const w = 7.5 + rand() * 5.0;
      const d = 6.2 + rand() * 4.2;
      const wallH = 3.2 + rand() * 2.4;
      const yaw = Math.round((rand() * Math.PI * 2) / (Math.PI * 0.5)) * (Math.PI * 0.5) + (rand() - 0.5) * 0.25;

      const color = new T.Color(wallPalette[Math.floor(rand() * wallPalette.length)]);
      const floor = shell(x, z, yaw, w, d, wallH, color);
      if (floor == null) continue;
      const roofHeight = 1.9 + rand() * 0.9;
      dummy.position.set(x, floor + wallH + roofHeight/2, -z);
      dummy.rotation.set(0, yaw, 0);
      dummy.scale.set(w + 0.9, roofHeight, d + 0.9);
      dummy.updateMatrix();
      cTmp.setHex(roofPalette[Math.floor(rand() * roofPalette.length)]);
      roofs.push({ m: dummy.matrix.clone(), c: cTmp.clone() });

      const r = Math.hypot(w, d) * 0.5;
      placed.push({ x, z, r });
      added++;

      // Companion fence posts & supply crates beside ~60% of houses
      if (rand() < 0.65) {
        const fx = x + Math.cos(yaw) * (w * 0.68);
        const fz = z - Math.sin(yaw) * (w * 0.68);
        const fh = field.height(fx, fz);
        dummy.position.set(fx, fh + 0.5, -fz);
        dummy.rotation.set(0, yaw, 0);
        dummy.scale.set(1.2, 1.0, 1.2);
        dummy.updateMatrix();
        crates.push(dummy.matrix.clone());
      }
      if (rand() < 0.55) {
        for (let fp = -1; fp <= 1; fp++) {
          const px = x + Math.cos(yaw + 1.57) * (d * 0.72) + Math.cos(yaw) * (fp * 2.4);
          const pz = z - Math.sin(yaw + 1.57) * (d * 0.72) - Math.sin(yaw) * (fp * 2.4);
          const ph = field.height(px, pz);
          dummy.position.set(px, ph + 0.55, -pz);
          dummy.rotation.set(0, yaw, 0);
          dummy.scale.set(0.16, 1.25, 0.16);
          dummy.updateMatrix();
          posts.push(dummy.matrix.clone());
        }
      }
    }

    // 2. Timber sheds, workshops & garages around yards
    let shedAdded = 0;
    for (let tries = 0; tries < shedTargets * 10 && shedAdded < shedTargets; tries++) {
      const ang = rand() * Math.PI * 2;
      const dist = 24 + rand() * (radiusMax * 0.85);
      const x = s.east_m + Math.cos(ang) * dist;
      const z = s.north_m + Math.sin(ang) * dist;
      if (!isClear(x, z, 9)) continue;
      if (placed.some((p) => Math.hypot(p.x - x, p.z - z) < p.r + 6.5)) continue;
      const w = 3.6 + rand() * 2.8;
      const d = 3.0 + rand() * 2.4;
      const sh = 2.5 + rand() * 0.9;
      const yaw = rand() * Math.PI * 2;
      if (shell(x, z, yaw, w, d, sh, new T.Color(0x62503e), true) == null) continue;
      shedCount++;
      placed.push({ x, z, r: Math.hypot(w, d) * 0.5 });
      shedAdded++;
    }

    // 3. Roadside concrete Jersey barriers & stacked supply crates
    if (isMajor) {
      for (let b = 0; b < 5; b++) {
        const ang = (b / 5) * Math.PI * 2 + rand() * 0.6;
        const dist = 19 + rand() * 24;
        const x = s.east_m + Math.cos(ang) * dist;
        const z = s.north_m + Math.sin(ang) * dist;
        if (placed.some((p) => Math.hypot(p.x - x, p.z - z) < p.r + 2.5)) continue;
        const h = field.height(x, z);
        if (x > 6020 && z < 2050 && h < 0.6) continue;
        dummy.position.set(x, h + 0.42, -z);
        dummy.rotation.set(0, ang + Math.PI * 0.5, 0);
        dummy.scale.set(2.4, 0.85, 0.65);
        dummy.updateMatrix();
        barriers.push(dummy.matrix.clone());
      }
    }
  }

  // Reuse the terrain concrete texture.
  const wallMat = new T.MeshStandardMaterial({
    map: textures.concrete?.color || null,
    roughness: 0.92,
    metalness: 0.0,
  });
  const roofMat = new T.MeshStandardMaterial({
    roughness: 0.86,
    metalness: 0.08,
  });
  const shedMat = new T.MeshStandardMaterial({
    color: 0x62503e,
    roughness: 0.94,
  });
  const crateMat = new T.MeshStandardMaterial({
    color: 0x7d6548,
    roughness: 0.9,
  });
  const barrierMat = new T.MeshStandardMaterial({
    color: 0x7e807a,
    roughness: 0.95,
  });

  const group = new T.Group();
  group.name = "SettlementInfill";

  if (walls.length) {
    const wallGeo = new T.BoxGeometry(1, 1, 1);
    const mesh = new T.InstancedMesh(wallGeo, wallMat, walls.length);
    walls.forEach((w, i) => {
      mesh.setMatrixAt(i, w.m);
      mesh.setColorAt(i, w.c);
    });
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    group.add(mesh);
  }
  if (roofs.length) {
    // 4-sided pyramid stretched horizontally forms a crisp pitched gable roof in 8 tris!
    const roofGeo = new T.ConeGeometry(0.71, 1, 4);
    roofGeo.rotateY(Math.PI * 0.25);
    const mesh = new T.InstancedMesh(roofGeo, roofMat, roofs.length);
    roofs.forEach((r, i) => {
      mesh.setMatrixAt(i, r.m);
      mesh.setColorAt(i, r.c);
    });
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    group.add(mesh);
  }
  const panelMatrix = (m,open) => open ? m.clone().multiply(new T.Matrix4().makeTranslation(0, 1, 0).scale(new T.Vector3(1, 0.01, 1))) : m;
  const doors = new T.InstancedMesh(new T.BoxGeometry(), shedMat, panels.length);
  panels.forEach(({m}, i) => doors.setMatrixAt(i, m));
  doors.castShadow = doors.receiveShadow = true;
  group.add(doors);
  if (crates.length) {
    const mesh = new T.InstancedMesh(new T.BoxGeometry(1, 1, 1), crateMat, crates.length);
    crates.forEach((m, i) => mesh.setMatrixAt(i, m));
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    group.add(mesh);
  }
  if (barriers.length) {
    const mesh = new T.InstancedMesh(new T.BoxGeometry(1, 1, 1), barrierMat, barriers.length);
    barriers.forEach((m, i) => mesh.setMatrixAt(i, m));
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    group.add(mesh);
  }
  if (posts.length) {
    const mesh = new T.InstancedMesh(new T.BoxGeometry(1, 1, 1), shedMat, posts.length);
    posts.forEach((m, i) => mesh.setMatrixAt(i, m));
    group.add(mesh);
  }

  scene.add(group);

  // Each padded footprint is smaller than 32 m. Index overlapping cells so
  // movement, nearby melee checks and interaction prompts only scan local lots.
  const cells = new Map();
  const key = (x, z) => Math.floor(x/32)*1024 + Math.floor(z/32);
  panels.forEach(({building: b}, i) => {
    b.index = i;
    for (let x = Math.floor((b.x-14)/32); x <= Math.floor((b.x+14)/32); x++) {
      for (let z = Math.floor((b.z-14)/32); z <= Math.floor((b.z+14)/32); z++) {
        const id = x*1024+z;
        if (!cells.has(id)) cells.set(id, []);
        cells.get(id).push(b);
      }
    }
  });
  function nearby(x, z) {
    return cells.get(key(x,z))?.find(b => Math.abs(x-b.x) < 10 && Math.abs(z-b.z) < 10 &&
      Math.abs((x-b.x)*b.c + (z-b.z)*b.s) <= b.w/2+1.6 &&
      Math.abs((x-b.x)*b.s - (z-b.z)*b.c) <= b.d/2+1.6);
  }
  return {
    houseCount: colliders.length - shedCount,
    shedCount,
    footprints: placed,
    openPanels: () => panels.flatMap(({building},i)=>building.open ? [i] : []),
    restorePanels(indices) {
      const opened = new Set(Array.isArray(indices) ? indices : []);
      panels.forEach(({building:b,m},i)=>{
        b.open=opened.has(i);
        doors.setMatrixAt(i,panelMatrix(m,b.open));
      });
      doors.instanceMatrix.needsUpdate=true;
      doors.boundingSphere=null;
    },
    nearest(p) {
      let best;
      cells.get(key(p.x,p.z))?.forEach(b => {
        const i = b.index;
        const m = panels[i].m;
        const distance = Math.hypot(p.x-b.dx, p.z-b.dz);
        if (distance > 3 || distance >= (best?.distance ?? Infinity)) return;
        best = {
          kind: "panel", distance,
          label: b.open ? "[E] Close door" : "[E] Open door",
          toggle() {
            if (b.open && Math.abs((p.x-b.x)*b.s-(p.z-b.z)*b.c-b.d/2) < 0.6 &&
                Math.abs((p.x-b.x)*b.c+(p.z-b.z)*b.s) < 1.35) return false;
            b.open = !b.open;
            doors.setMatrixAt(i, panelMatrix(m,b.open));
            doors.instanceMatrix.needsUpdate = true;
            doors.boundingSphere = null;
            return true;
          },
        };
      });
      return best;
    },
    floorAt(x, z) {
      const b = nearby(x,z);
      if (b && Math.abs((x-b.x)*b.c+(z-b.z)*b.s) <= b.w/2 &&
          Math.abs((x-b.x)*b.s-(z-b.z)*b.c) <= b.d/2) return b.floor;
    },
    blocked(x, z, radius = 0.45) {
      const b = nearby(x,z);
      if (!b) return false;
      const u = Math.abs((x-b.x)*b.c+(z-b.z)*b.s);
      const v = (x-b.x)*b.s-(z-b.z)*b.c;
      if (u > b.w/2+radius || Math.abs(v) > b.d/2+radius) return false;
      if (u >= b.w/2-0.2-radius || v <= -b.d/2+0.2+radius) return true;
      return v >= b.d/2-0.2-radius && (!b.open || u+radius >= 0.9);
    },
    shotDistance(ray, limit, panelsHit = null) {
      const local = new T.Ray(), hit = new T.Vector3();
      const dir = ray.direction;
      const candidates = limit < 5 ? cells.get(key(ray.origin.x,-ray.origin.z)) : colliders;
      if (!candidates) return limit;
      for (const b of candidates) {
        const x = ray.origin.x-b.x, z = ray.origin.z+b.z;
        if (Math.abs(x)>limit+10 || Math.abs(z)>limit+10) continue;
        local.origin.set(x*b.c-z*b.s, ray.origin.y, x*b.s+z*b.c);
        local.direction.set(dir.x*b.c-dir.z*b.s, dir.y, dir.x*b.s+dir.z*b.c);
        for (const part of b.parts) {
          if (part.door && b.open) continue;
          if (!local.intersectBox(part.box, hit)) continue;
          const distance = hit.distanceTo(local.origin);
          if (distance >= limit) continue;
          if (part.door && panelsHit) {
            panelsHit.push({ object: part, thin: true, distance, point: ray.at(distance, new T.Vector3()) });
          } else limit = distance;
        }
      }
      return limit;
    },
  };
}
