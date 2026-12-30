import * as T from "three";

/**
 * Civil structures, horizon mountains, dam wall, separated crossings, rail tracks,
 * overhead cable spans, raised boardwalk causeways, and practical landmark lamps.
 */
export function buildStructures(scene, world, field, textures, tileOccTex = null) {
  const concreteMat = new T.MeshStandardMaterial({
    map: textures.concrete?.color || null,
    normalMap: textures.concrete?.normal || null,
    roughnessMap: textures.concrete?.roughness || null,
    color: 0x9aa09a,
    roughness: 0.88,
  });
  const woodMat = new T.MeshStandardMaterial({
    color: 0x5c4734,
    roughness: 0.92,
  });
  const steelMat = new T.MeshStandardMaterial({
    color: 0x43484c,
    metalness: 0.78,
    roughness: 0.42,
  });
  const cableMat = new T.LineBasicMaterial({ color: 0x454b4f, transparent: true, opacity: 0.55, fog: true });

  // 1. Three concentric ridged alpine mountain horizon layers (KarstRim 0..2)
  function hash2(ix, iy) {
    const n = Math.sin(ix * 127.1 + iy * 311.7) * 43758.5453123;
    return n - Math.floor(n);
  }
  function vnoise(x, y) {
    const ix = Math.floor(x), iy = Math.floor(y);
    const fx = x - ix, fy = y - iy;
    const ux = fx * fx * (3 - 2 * fx), uy = fy * fy * (3 - 2 * fy);
    return (
      hash2(ix, iy) * (1 - ux) * (1 - uy) +
      hash2(ix + 1, iy) * ux * (1 - uy) +
      hash2(ix, iy + 1) * (1 - ux) * uy +
      hash2(ix + 1, iy + 1) * ux * uy
    );
  }
  function ridge(x, y) {
    let s = 0, a = 0.5, f = 1.0;
    for (let i = 0; i < 4; i++) {
      const r = 1 - Math.abs(vnoise(x * f, y * f) * 2 - 1);
      s += r * r * a;
      f *= 2.05;
      a *= 0.5;
    }
    return s;
  }

  const cx = 4000, cy = 3000, spanX = 8000 * 0.72, spanY = 6000 * 0.725;
  for (let layer = 0; layer < 3; layer++) {
    const segs = 128, rings = 10;
    const verts = [], idx = [];
    for (let j = 0; j < rings; j++) {
      for (let k = 0; k < segs; k++) {
        const a = (k * Math.PI * 2) / segs;
        const r = 400 + layer * 780 + j * 145;
        const x = cx + (spanX + r) * Math.cos(a);
        const y = cy + (spanY + r) * Math.sin(a);
        const n = ridge(x / 530 + layer * 2.1, y / 530 + 0.5);
        const h = 30 + Math.sin((Math.PI * j) / (rings - 1)) * (210 + layer * 165 + 310 * n);
        verts.push(x, h, -y);
        if (j > 0) {
          const p = j * segs + k;
          const q = j * segs + ((k + 1) % segs);
          idx.push(p - segs, q - segs, q, p - segs, q, p);
        }
      }
    }
    const geo = new T.BufferGeometry();
    geo.setAttribute("position", new T.Float32BufferAttribute(verts, 3));
    geo.setIndex(idx);
    geo.computeVertexNormals();
    const mat = new T.MeshStandardMaterial({
      color: new T.Color(0.24 + 0.08 * layer, 0.31 + 0.07 * layer, 0.36 + 0.08 * layer),
      roughness: 0.96,
      metalness: 0.0,
    });
    const mesh = new T.Mesh(geo, mat);
    mesh.receiveShadow = false;
    mesh.castShadow = false;
    scene.add(mesh);
  }

  // 1b. Continuous low-detail outer valley skirt connecting streaming tiles to the KarstRim peaks
  // (eliminates the floating square tile boundary in aerial & vista views!)
  {
    const nx = 112, nz = 84;
    const x0 = -1600, x1 = 9600, z0 = -1600, z1 = 7600;
    const verts = new Float32Array((nx + 1) * (nz + 1) * 3);
    const cols = new Float32Array((nx + 1) * (nz + 1) * 3);
    const idx = [];
    for (let j = 0; j <= nz; j++) {
      const north = z0 + (j / nz) * (z1 - z0);
      for (let i = 0; i <= nx; i++) {
        const east = x0 + (i / nx) * (x1 - x0);
        const clampedE = Math.max(0, Math.min(8000, east));
        const clampedN = Math.max(0, Math.min(6000, north));
        const outside = Math.hypot(east - clampedE, north - clampedN);
        const baseY = field.baseElevation(clampedE, clampedN) - 1.45 + Math.min(180, outside * 0.11);
        const k = j * (nx + 1) + i;
        verts[k * 3 + 0] = east;
        verts[k * 3 + 1] = baseY;
        verts[k * 3 + 2] = -north;
        const elevT = Math.max(0, Math.min(1, (baseY - 40) / 190));
        cols[k * 3 + 0] = 0.11 + elevT * 0.06;
        cols[k * 3 + 1] = 0.15 + elevT * 0.04;
        cols[k * 3 + 2] = 0.08 + elevT * 0.05;
      }
    }
    for (let j = 0; j < nz; j++) {
      for (let i = 0; i < nx; i++) {
        const a = j * (nx + 1) + i;
        const b = a + 1;
        const c = a + (nx + 1);
        const d = c + 1;
        idx.push(a, b, d, a, d, c);
      }
    }
    const skirtGeo = new T.BufferGeometry();
    skirtGeo.setAttribute("position", new T.BufferAttribute(verts, 3));
    skirtGeo.setAttribute("color", new T.BufferAttribute(cols, 3));
    skirtGeo.setIndex(idx);
    skirtGeo.computeVertexNormals();
    const skirtMat = new T.MeshStandardMaterial({
      vertexColors: true,
      roughness: 0.98,
      metalness: 0.0,
    });
    if (tileOccTex) {
      skirtMat.onBeforeCompile = (shader) => {
        shader.uniforms.uTileOcc = { value: tileOccTex };
        shader.vertexShader =
          `varying vec2 vSkirtEN;\n` +
          shader.vertexShader.replace(
            "#include <worldpos_vertex>",
            `#include <worldpos_vertex>
            vec4 swp = modelMatrix * vec4(transformed, 1.0);
            vSkirtEN = vec2(swp.x, -swp.z);`,
          );
        shader.fragmentShader =
          `uniform sampler2D uTileOcc;\nvarying vec2 vSkirtEN;\n` +
          shader.fragmentShader.replace(
            "#include <clipping_planes_fragment>",
            `#include <clipping_planes_fragment>
            vec2 occUv = vSkirtEN / vec2(8160.0, 6240.0);
            if (occUv.x >= 0.0 && occUv.x < 1.0 && occUv.y >= 0.0 && occUv.y < 1.0) {
              if (texture2D(uTileOcc, occUv).r > 0.5) discard;
            }`,
          );
      };
    }
    const skirtMesh = new T.Mesh(skirtGeo, skirtMat);
    skirtMesh.castShadow = false;
    skirtMesh.receiveShadow = false;
    scene.add(skirtMesh);
  }

  // 2. D1-D2 curved concrete gravity dam wall (matching build_karst_valley_map.py)
  const damPts = field.damPts;
  const damVerts = [], damIdx = [];
  for (let i = 0; i < damPts.length; i++) {
    const [dx, dy] = damPts[i];
    damVerts.push(dx, 165, -dy);
    damVerts.push(dx, 134, -dy);
    damVerts.push(dx + 14, 134, -(dy - 18));
    damVerts.push(dx + 8, 165, -(dy - 10));
    if (i > 0) {
      const b = (i - 1) * 4, c = i * 4;
      damIdx.push(b, c, c + 3, b, c + 3, b + 3);
      damIdx.push(b, b + 1, c + 1, b, c + 1, c);
      damIdx.push(b + 3, c + 3, c + 2, b + 3, c + 2, b + 2);
      damIdx.push(b + 1, b + 2, c + 2, b + 1, c + 2, c + 1);
    }
  }
  const damGeo = new T.BufferGeometry();
  damGeo.setAttribute("position", new T.Float32BufferAttribute(damVerts, 3));
  damGeo.setIndex(damIdx);
  damGeo.computeVertexNormals();
  const dam = new T.Mesh(damGeo, concreteMat);
  dam.castShadow = true;
  dam.receiveShadow = true;
  scene.add(dam);

  // 3. Grade-separated crossings (6 canonical crossings with exact recorded clearances)
  // Index the rendered deck rectangles by map cell. A low route can pass
  // beneath an elevated crossing without snapping up to the bridge.
  const surfaces = new Map();
  function addSurface(x, z, yaw, width, depth, y) {
    const r = Math.hypot(width, depth) / 2;
    const surface = { x, z, c: Math.cos(yaw), s: Math.sin(yaw), width, depth, y };
    for (let i = Math.floor((x-r)/32); i <= Math.floor((x+r)/32); i++) {
      for (let j = Math.floor((z-r)/32); j <= Math.floor((z+r)/32); j++) {
        const key = i*1024 + j;
        if (!surfaces.has(key)) surfaces.set(key, []);
        surfaces.get(key).push(surface);
      }
    }
  }
  const crossings = world.separated_crossings || [];
  const deckGeo = new T.BoxGeometry(1, 0.55, 1);
  const pillarGeo = new T.BoxGeometry(0.9, 1, 0.9);
  const railGeo = new T.BoxGeometry(0.14, 0.14, 1);
  for (const sc of crossings) {
    const baseY = field.height(sc.east_m, sc.north_m);
    const deckY = baseY + sc.clearance_m;
    const isRailBridge = sc.id.includes("Bridge") || sc.id.includes("Road_Over");
    const width = isRailBridge ? 8.5 : 3.2;
    const span = sc.id.includes("CableWalk") ? 48 : 34;
    const group = new T.Group();
    group.position.set(sc.east_m, baseY, -sc.north_m);
    if (sc.id.includes("CableWalk")) group.rotation.y = 0.35;
    else if (sc.id.includes("Fig8")) group.rotation.y = 0.85;
    else if (sc.id.includes("K4")) group.rotation.y = Math.PI * 0.5;

    const deck = new T.Mesh(deckGeo, isRailBridge ? concreteMat : steelMat);
    deck.scale.set(width, 1, span);
    deck.position.y = sc.clearance_m;
    deck.castShadow = true;
    deck.receiveShadow = true;
    group.add(deck);
    addSurface(sc.east_m, sc.north_m, group.rotation.y, width, span, deckY + 0.275);

    // Side guardrails
    for (const sx of [-width * 0.48, width * 0.48]) {
      const guard = new T.Mesh(railGeo, steelMat);
      guard.scale.set(1, 6, span);
      guard.position.set(sx, sc.clearance_m + 0.65, 0);
      group.add(guard);
    }
    // Support piers at span ends (preserving lower route clearance!)
    for (const sz of [-span * 0.44, span * 0.44]) {
      for (const sx of [-width * 0.4, width * 0.4]) {
        const pier = new T.Mesh(pillarGeo, concreteMat);
        pier.scale.set(1, sc.clearance_m + 2.0, 1);
        pier.position.set(sx, (sc.clearance_m - 2.0) * 0.5, sz);
        pier.castShadow = true;
        pier.receiveShadow = true;
        group.add(pier);
      }
    }
    scene.add(group);
  }

  // 4. Overhead cable/chairline/lift spans (exact start/end + realistic catenary sag)
  for (const r of world.routes) {
    if (!["overhead", "lift"].includes(r.kind)) continue;
    const pts = [];
    for (let i = 0; i < r.points.length - 1; i++) {
      const a = r.points[i], b = r.points[i + 1];
      const ya = Math.max(field.height(a.east_m, a.north_m), a.elev_m || 0) + (r.kind === "overhead" ? 11 : 4);
      const yb = Math.max(field.height(b.east_m, b.north_m), b.elev_m || 0) + (r.kind === "overhead" ? 11 : 4);
      const steps = 12;
      for (let s = 0; s <= steps; s++) {
        const t = s / steps;
        const sag = Math.sin(t * Math.PI) * (r.kind === "overhead" ? 2.4 : 0.8);
        pts.push(new T.Vector3(
          a.east_m + (b.east_m - a.east_m) * t,
          ya + (yb - ya) * t - sag,
          -(a.north_m + (b.north_m - a.north_m) * t),
        ));
      }
    }
    if (pts.length > 1) {
      scene.add(new T.Line(new T.BufferGeometry().setFromPoints(pts), cableMat));
    }
  }

  // 5. Raised wooden boardwalks where routes dip below water + steel rails on rail routes
  const boardwalkMatrices = [];
  const sleeperMatrices = [];
  const dummy = new T.Object3D();
  for (const r of world.routes) {
    if (["lift", "overhead"].includes(r.kind)) continue;
    const isRail = r.kind === "rail";
    const waterY = r.id[0] === "C" ? field.lake.z : 0.0;
    for (let i = 0; i < r.points.length - 1; i++) {
      const a = r.points[i], b = r.points[i + 1];
      const len = Math.hypot(b.east_m - a.east_m, b.north_m - a.north_m);
      const yaw = Math.atan2(-(b.north_m - a.north_m), b.east_m - a.east_m);
      const step = isRail ? 1.8 : 2.6;
      const count = Math.ceil(len / step);
      for (let k = 0; k < count; k++) {
        const t = (k + 0.5) / count;
        const x = a.east_m + (b.east_m - a.east_m) * t;
        const z = a.north_m + (b.north_m - a.north_m) * t;
        const h = field.height(x, z);
        if (isRail) {
          dummy.position.set(x, h + 0.09, -z);
          dummy.rotation.set(0, -yaw, 0);
          dummy.scale.set(1, 1, 1);
          dummy.updateMatrix();
          sleeperMatrices.push(dummy.matrix.clone());
        } else if (
          ((x > 6020 && z < 2050 && h < 0.15) ||
            (z > 4400 && field.lakeDist(x, z) < 1.03 && h < field.lake.z + 0.1)) &&
          boardwalkMatrices.length < 3000
        ) {
          dummy.position.set(x, waterY + 0.35, -z);
          dummy.rotation.set(0, -yaw, 0);
          const length = len / count + 0.02;
          dummy.scale.set(length / 2.55, 1, r.width_m / 2.2);
          addSurface(x, z, -yaw, length, r.width_m, waterY + 0.46);
          dummy.updateMatrix();
          boardwalkMatrices.push(dummy.matrix.clone());
        }
      }
    }
  }
  if (boardwalkMatrices.length) {
    const bw = new T.InstancedMesh(new T.BoxGeometry(2.55, 0.22, 2.2), woodMat, boardwalkMatrices.length);
    boardwalkMatrices.forEach((m, i) => bw.setMatrixAt(i, m));
    bw.receiveShadow = true;
    bw.castShadow = true;
    scene.add(bw);
  }
  if (sleeperMatrices.length) {
    const sl = new T.InstancedMesh(new T.BoxGeometry(0.28, 0.14, 2.3), woodMat, sleeperMatrices.length);
    sleeperMatrices.forEach((m, i) => sl.setMatrixAt(i, m));
    sl.receiveShadow = true;
    scene.add(sl);
  }

  // 6. Practical landmark lamps (sodium amber + safety orange beacons) activated by weather/night
  // The landmarks are spaced farther apart than the lights' 28 m range.
  // Reuse one light so every fragment avoids evaluating 14 distant lamps.
  const practicalLights = [];
  const nearestLamp = new T.PointLight(0xffad52, 0, 28, 1.8);
  scene.add(nearestLamp);
  const lampGroup = new T.Group();
  const poleGeo = new T.CylinderGeometry(0.06, 0.09, 5.2, 6);
  const bulbGeo = new T.SphereGeometry(0.19, 8, 6);
  const bulbMat = new T.MeshStandardMaterial({
    color: 0xffd088,
    emissive: 0xff9e38,
    emissiveIntensity: 0.4,
  });
  const keySites = ["I1", "I2", "A1", "A4", "B2", "C1", "D1", "E3", "F1", "G1", "H1", "J1", "K2", "L2"];
  for (const sid of keySites) {
    const s = world.sites.find((a) => a.id === sid);
    if (!s) continue;
    const lx = s.east_m + 10.5;
    const lz = s.north_m - 11.5;
    const ly = sid === "L2" ? 0.35 : field.height(lx, lz);
    const pole = new T.Mesh(poleGeo, steelMat);
    pole.position.set(lx, ly + 2.6, -lz);
    pole.castShadow = true;
    lampGroup.add(pole);
    const bulb = new T.Mesh(bulbGeo, bulbMat);
    bulb.position.set(lx, ly + 5.25, -lz);
    lampGroup.add(bulb);
    practicalLights.push(new T.Vector3(lx, ly + 5.1, -lz));
  }
  scene.add(lampGroup);

  return {
    surfaceHeight(x, z, feet, base) {
      const candidates = surfaces.get(Math.floor(x/32)*1024 + Math.floor(z/32));
      if (!candidates) return base;
      for (const b of candidates) {
        if (b.y <= base || b.y > feet + 0.88) continue;
        const dx = x-b.x, dz = z-b.z;
        if (Math.abs(dx*b.c + dz*b.s) <= b.width/2 &&
            Math.abs(dx*b.s - dz*b.c) <= b.depth/2) base = b.y;
      }
      return base;
    },
    update(camPos, boost) {
      bulbMat.emissiveIntensity = 0.25 + boost * 3.8;
      let nearest = 160 * 160;
      for (const position of practicalLights) {
        const dist = position.distanceToSquared(camPos);
        if (dist < nearest) {
          nearest = dist;
          nearestLamp.position.copy(position);
        }
      }
      nearestLamp.intensity = nearest < 160 * 160 ? boost * 18 : 0;
    },
  };
}
