/**
 * Phase 02 — Terrain and Settlements world helpers (items 016–030).
 *
 * Keeps Phase 02 geometry, biome scattering, distant horizon scenery,
 * destruction/interactive props, environmental storytelling, interior dressing,
 * and QA collision overlay isolated from Phase 01 lighting/post-processing code.
 *
 * Coordinates: simulation uses metres (+X east, +Z north).
 * Three.js / glTF presentation uses (+X east, +Y up, -Z north).
 */
import * as T from 'three';

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * Pure data helper (usable from Node QA tests without WebGL) that computes
 * ground exclusion, grass clump transforms, biome understory/timber layers,
 * 50 m route-sector dressing props, destructible surface specs, and interactive tags.
 */
export function buildWorldP02Data(world, seed = 11) {
  const rand = mulberry32(seed * 7919 + 31);

  const isInsideBuilding = (x, z, pad = 1.5) => {
    for (const s of world.sites) {
      if (s.room) {
        if (Math.abs(x - s.x) < s.w / 2 + pad && Math.abs(z - s.z) < s.d / 2 + pad) return true;
        // Gravel approach walk south of entrance
        if (Math.abs(x - s.x) < 1.35 + pad * 0.25 && z >= s.z - 22.5 && z <= s.z - s.d / 2) {
          return true;
        }
      } else {
        const hx = s.hx ?? 6;
        const hz = s.hz ?? 5;
        if (Math.abs(x - s.x) < hx + pad && Math.abs(z - s.z) < hz + pad) return true;
      }
    }
    return false;
  };

  const isGrassExcluded = (x, z) => {
    if (isInsideBuilding(x, z, 1.5)) return true;
    if (world.onRoad(x, z, 4.2)) return true;
    // Parked hatchback pad & service annex
    if (Math.hypot(x - 940.5, z - 979) < 4.5) return true;
    if (Math.hypot(x - 976, z - 977) < 4.0) return true;
    if (Math.abs(x - 1680) < 3.5 && Math.abs(z - 1398) < 3.0) return true;
    return false;
  };

  // Seeded grass clump instances around West Road, Clinic, Pad, I4, and sample sites.
  const grass = [];
  const grassZones = [
    { cx: 959, cz: 964, rx: 75, rz: 75, count: 420 },
    { cx: 1000, cz: 1000, rx: 65, rz: 65, count: 220 },
    { cx: 1658, cz: 1368, rx: 85, rz: 85, count: 320 },
    { cx: 1310, cz: 1185, rx: 120, rz: 60, count: 180 },
  ];
  for (const z of grassZones) {
    let attempts = 0;
    let added = 0;
    while (added < z.count && attempts < z.count * 6) {
      attempts++;
      const x = z.cx + (rand() * 2 - 1) * z.rx;
      const pz = z.cz + (rand() * 2 - 1) * z.rz;
      if (isGrassExcluded(x, pz)) continue;
      const y = world.ground(x, pz);
      grass.push({
        x,
        z: pz,
        y,
        scale: 0.7 + rand() * 0.75,
        rot: rand() * Math.PI * 2,
        phase: rand() * Math.PI * 2,
      });
      added++;
    }
  }

  // Ground litter (small gravel stones, dry leaf cards, twigs) snapped exactly to terrain.
  const litter = [];
  for (const z of grassZones) {
    for (let i = 0; i < 65; i++) {
      const x = z.cx + (rand() * 2 - 1) * (z.rx * 0.9);
      const pz = z.cz + (rand() * 2 - 1) * (z.rz * 0.9);
      if (isInsideBuilding(x, pz, 0.2)) continue;
      const y = world.ground(x, pz);
      const onShoulder = world.onRoad(x, pz, 4.4) && !world.onRoad(x, pz, 2.8);
      litter.push({
        x,
        z: pz,
        y,
        kind: onShoulder ? 'stone' : rand() < 0.55 ? 'leaf' : 'twig',
        scale: 0.5 + rand() * 0.9,
        rot: rand() * Math.PI * 2,
      });
    }
  }

  // Forest biome layers (item 020): canopy, understory shrubs, and fallen timber.
  // Kept clear of roads, building aprons, and escape corridors.
  const understory = [];
  const fallenTimber = [];
  const biomeCenters = [
    { id: 'pine_B', cx: 2550, cz: 4600, rx: 120, rz: 80, biome: 'pine' },
    { id: 'mixed_I', cx: 1170, cz: 1120, rx: 120, rz: 80, biome: 'mixed' },
    { id: 'karst_E', cx: 1330, cz: 3040, rx: 120, rz: 80, biome: 'karst' },
    { id: 'wr_edge', cx: 959, cz: 1020, rx: 80, rz: 50, biome: 'mixed' },
    { id: 'i4_edge', cx: 1650, cz: 1390, rx: 90, rz: 60, biome: 'mixed' },
  ];
  for (const bc of biomeCenters) {
    const shrubCount = bc.biome === 'karst' ? 28 : 42;
    for (let i = 0; i < shrubCount; i++) {
      const x = bc.cx + (rand() * 2 - 1) * bc.rx;
      const z = bc.cz + (rand() * 2 - 1) * bc.rz;
      if (isGrassExcluded(x, z)) continue;
      understory.push({
        x,
        z,
        y: world.ground(x, z),
        biome: bc.biome,
        scale: 0.55 + rand() * 0.75,
        rot: rand() * Math.PI * 2,
      });
    }
    const logCount = bc.biome === 'karst' ? 5 : 9;
    for (let i = 0; i < logCount; i++) {
      const x = bc.cx + (rand() * 2 - 1) * (bc.rx * 0.85);
      const z = bc.cz + (rand() * 2 - 1) * (bc.rz * 0.85);
      if (isGrassExcluded(x, z)) continue;
      // Keep minimum 3.5 m clearance from existing tree trunks and road lanes
      if (world.trees.some((t) => Math.hypot(t.x - x, t.z - z) < 3.5)) continue;
      fallenTimber.push({
        x,
        z,
        y: world.ground(x, z),
        len: 2.2 + rand() * 2.6,
        radius: 0.14 + rand() * 0.11,
        rot: rand() * Math.PI,
      });
    }
  }

  // Environmental storytelling & 50 m route sector dressing (items 024 & 025).
  // Staged strictly outside the road centerline (|offset| >= 3.2 m) and building doors.
  const storytellingProps = [
    // West Road approach evacuation & treatment cues
    { id: 'wr_cones_1', kind: 'cone_pair', x: 946.4, z: 958.0, yaw: 0.2, sector: 0, layer: 'fg' },
    { id: 'wr_luggage_1', kind: 'luggage', x: 938.2, z: 974.5, yaw: 0.7, sector: 0, layer: 'fg' },
    { id: 'wr_stretcher_1', kind: 'stretcher', x: 952.8, z: 951.8, yaw: 0.0, sector: 0, layer: 'fg' },
    { id: 'wr_barricade_1', kind: 'sandbags', x: 966.2, z: 949.2, yaw: 0.3, sector: 0, layer: 'fg' },
    { id: 'wr_drums_1', kind: 'drum_cluster', x: 949.2, z: 983.5, yaw: 0.5, sector: 1, layer: 'fg' },
    { id: 'wr_triage_board', kind: 'notice', x: 955.2, z: 944.0, yaw: 0.0, sector: 0, layer: 'fg' },
    { id: 'wr_crates_1', kind: 'crate_stack', x: 986.5, z: 968.0, yaw: 0.4, sector: 1, layer: 'mg' },
    // Crossing / Helipad I2 approach cover
    { id: 'cr_cover_1', kind: 'sandbags', x: 991.5, z: 992.0, yaw: -0.4, sector: 2, layer: 'fg' },
    { id: 'cr_drums_2', kind: 'drum_cluster', x: 1008.0, z: 994.0, yaw: 0.9, sector: 2, layer: 'fg' },
  ];

  // Fill every 50 m sector along the I2 (987,1013) -> I4 (1667,1385) garden run
  // with purposeful cover or a distance marker (item 025).
  const gx0 = 987, gz0 = 1013, gx1 = 1667, gz1 = 1385;
  const gLen = Math.hypot(gx1 - gx0, gz1 - gz0);
  const perpX = -(gz1 - gz0) / gLen;
  const perpZ = (gx1 - gx0) / gLen;
  const sectorCount = Math.ceil(gLen / 50);
  for (let s = 0; s < sectorCount; s++) {
    const d = Math.min(gLen - 12, s * 50 + 25);
    const t = d / gLen;
    const side = s % 2 === 0 ? 4.8 : -4.8;
    const x = gx0 + (gx1 - gx0) * t + perpX * side;
    const z = gz0 + (gz1 - gz0) * t + perpZ * side;
    storytellingProps.push({
      id: `garden_sector_${s}`,
      kind: s % 3 === 0 ? 'crate_stack' : s % 3 === 1 ? 'sandbags' : 'culvert_marker',
      x,
      z,
      yaw: Math.atan2(gx1 - gx0, gz1 - gz0),
      sector: s + 3,
      layer: s % 2 === 0 ? 'mg' : 'fg',
    });
  }
  for (const prop of storytellingProps) {
    prop.y = world.ground(prop.x, prop.z);
  }

  // Interior functional furnishing bounds for I1 Clinic and I01 Deni's Cottage (item 023).
  // Positioned strictly clear of door swings (centre z doors) and 1.25 m circulation lanes.
  const interiors = [
    { id: 'cl_intake_desk', site: 'I1', dx: -4.2, dz: -3.2, w: 2.1, d: 0.75, h: 0.9, floor: 0.24, kind: 'desk' },
    { id: 'cl_wait_bench_1', site: 'I1', dx: 4.5, dz: -3.4, w: 1.9, d: 0.52, h: 0.46, floor: 0.24, kind: 'bench' },
    { id: 'cl_wait_bench_2', site: 'I1', dx: 4.5, dz: -1.8, w: 1.9, d: 0.52, h: 0.46, floor: 0.24, kind: 'bench' },
    { id: 'cl_triage_cart', site: 'I1', dx: -5.4, dz: 3.4, w: 0.9, d: 0.65, h: 0.85, floor: 0.24, kind: 'cart' },
    { id: 'cl_pharm_shelf', site: 'I1', dx: 6.8, dz: 3.4, w: 0.6, d: 2.4, h: 1.85, floor: 0.24, kind: 'shelf' },
    { id: 'i01_soup_table', site: 'I01', dx: -2.6, dz: -0.6, w: 1.2, d: 0.8, h: 0.76, floor: 0.32, kind: 'table' },
    { id: 'i01_trip_chair', site: 'I01', dx: 2.4, dz: -4.2, w: 0.48, d: 0.48, h: 0.52, floor: 0.32, kind: 'chair_fallen' },
    { id: 'i01_radio_shelf', site: 'I01', dx: 3.6, dz: 0.2, w: 0.55, d: 1.3, h: 1.1, floor: 0.32, kind: 'shelf' },
    { id: 'i01_sewing_desk', site: 'I01', dx: -2.9, dz: 3.2, w: 1.1, d: 0.6, h: 0.74, floor: 3.05, kind: 'desk' },
    { id: 'i01_bed', site: 'I01', dx: 3.1, dz: 3.8, w: 1.2, d: 2.0, h: 0.58, floor: 3.05, kind: 'bed' },
  ];

  // Destructible surface registry with exact synced collision openings (item 026).
  // All three required materials: glass, fence, furniture.
  const breakables = [
    { id: 'brk_clinic_glass_w', material: 'glass', x: 952.2, z: 952.8, w: 1.4, h: 1.2, d: 0.08, openW: 1.32, openH: 1.12 },
    { id: 'brk_clinic_glass_e', material: 'glass', x: 965.8, z: 952.8, w: 1.4, h: 1.2, d: 0.08, openW: 1.32, openH: 1.12 },
    { id: 'brk_garden_fence_1', material: 'fence', x: 1684.5, z: 1385.0, w: 1.6, h: 1.4, d: 0.1, openW: 1.54, openH: 1.38 },
    { id: 'brk_garden_fence_2', material: 'fence', x: 1694.0, z: 1385.0, w: 1.6, h: 1.4, d: 0.1, openW: 1.54, openH: 1.38 },
    { id: 'brk_i01_crate_1', material: 'furniture', x: 1622.6, z: 1331.4, w: 0.9, h: 0.85, d: 0.6, openW: 0.88, openH: 0.84 },
    { id: 'brk_wr_crate_1', material: 'furniture', x: 964.4, z: 947.2, w: 0.95, h: 0.85, d: 0.65, openW: 0.92, openH: 0.82 },
  ];
  for (const b of breakables) {
    b.y = world.ground(b.x, b.z);
    b.state = 'Intact';
  }

  // Tagged interactive environment sockets synced with WorldDeltaLog (item 027).
  const interactables = [
    { id: 'int_clinic_drawer_1', tag: 'drawer', x: 954.8, z: 955.8, label: 'Intake drawer' },
    { id: 'int_clinic_switch_1', tag: 'switch', x: 951.3, z: 956.4, label: 'Corridor switch' },
    { id: 'int_clinic_door_side', tag: 'door', x: 959.0, z: 952.8, label: 'Clinic south door' },
    { id: 'int_clinic_loot_1', tag: 'loot', x: 965.8, z: 962.4, label: 'Pharmacy tray' },
    { id: 'int_i01_drawer_1', tag: 'drawer', x: 1623.4, z: 1335.4, label: 'Kitchen drawer' },
    { id: 'int_i01_switch_1', tag: 'switch', x: 1625.2, z: 1331.1, label: 'Mudroom fuse' },
  ];
  for (const item of interactables) {
    item.y = world.ground(item.x, item.z);
  }

  return {
    grass,
    litter,
    understory,
    fallenTimber,
    storytellingProps,
    interiors,
    breakables,
    interactables,
    isGrassExcluded,
    isInsideBuilding,
  };
}

// Tapered bent blades and sprays of paired leaves share a shaded root gradient.
export function foliageGeometry(shrub, low) {
  const positions = [], colors = [], indices = [];
  const rand = mulberry32(shrub ? 417 : 67);
  function blade(x,y,z,a,length,rise,width,tone) {
    const base = positions.length/3;
    const c = Math.cos(a), s = Math.sin(a);
    for (const [t,w] of [[0,-1],[0,1],[.55,-.68],[.55,.68],[1,0]]) {
      const reach = length*t*t;
      positions.push(x+c*reach-s*w*width, y+rise*t+length*t*(1-t), z+s*reach+c*w*width);
      const shade = tone*(.46+.54*t);
      colors.push(shade,shade,.88*shade);
    }
    indices.push(base,base+1,base+2, base+2,base+1,base+3, base+2,base+3,base+4);
  }
  const count = shrub ? (low ? 9 : 19) : (low ? 6 : 13);
  for (let i=0; i<count; i++) {
    const a = i*2.4 + rand()*.42, r = Math.sqrt(rand());
    if (!shrub) {
      blade(.21*r*Math.cos(a),-.025,.21*r*Math.sin(a),a,.06+.17*r,
        .18+rand()*.28-.09*r,.012+.014*rand(),.8+rand()*.5);
      continue;
    }
    const h = .91-.48*r+rand()*.19, length = .55*r;
    blade(0,-.04,0,a,length,h,.022,.62);
    for (let j=2; j<=5; j++) {
      const t = j/5;
      for (const side of [-1,1]) {
        blade(length*t*t*Math.cos(a),h*t+length*t*(1-t)-.04,length*t*t*Math.sin(a),
          a+side*(.5+rand()),.19+rand()*.12,.13-.14*rand(),.057,.54+.66*t);
      }
    }
  }
  const geo = new T.BufferGeometry();
  geo.setAttribute('position', new T.Float32BufferAttribute(positions,3));
  geo.setAttribute('color', new T.Float32BufferAttribute(colors,3));
  geo.setIndex(indices);
  geo.computeVertexNormals();
  return geo;
}

// Keep only nearby meadow cells. Seed by coordinates so walking back through
// a cell restores the same plants. Fade before recycling the outer ring.
function meadow(world, excluded, mesh, attempts, seed) {
  const straw = new T.Color(0xb29a58);
  const cells = new Map(), dummy = new T.Object3D(), color = new T.Color();
  let last;
  return p => {
    const cx = Math.floor(p.x/10), cz = Math.floor(p.z/10);
    const key = cx+','+cz;
    if (key === last) return;
    last = key;
    const live = new Set();
    let index = 0;
    for (let x=cx-2; x<=cx+2; x++) for (let z=cz-2; z<=cz+2; z++) {
      const id = x+','+z;
      live.add(id);
      if (!cells.has(id)) {
        const rand = mulberry32(Math.imul(x,73856093)^Math.imul(z,19349663)^seed);
        const plants = [];
        for (let i=0; i<attempts; i++) {
          const u = (x+rand())*10, v = (z+rand())*10;
          const patch = Math.sin(u*.8+Math.sin(v)) + Math.cos(v*.67-u*.25);
          if (patch < -.85 || excluded(u,v) || world.water?.depth(u,v) > .04) continue;
          dummy.position.set(u,world.ground(u,v),-v);
          dummy.rotation.y = rand()*Math.PI*2;
          dummy.scale.setScalar(.76+.64*rand()+patch*.18);
          dummy.updateMatrix();
          color.setHex(0x738742).lerp(straw,rand()*.58).multiplyScalar(.83+.14*patch);
          plants.push([dummy.matrix.clone(), color.clone()]);
        }
        cells.set(id, plants);
      }
      for (const [matrix,tint] of cells.get(id)) {
        mesh.setMatrixAt(index,matrix);
        mesh.setColorAt(index++,tint);
      }
    }
    for (const id of cells.keys()) if (!live.has(id)) cells.delete(id);
    mesh.count = index;
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
    mesh.computeBoundingSphere();
  };
}

/**
 * Attaches all Phase 02 visual layers (grass, ground litter, biome understory/timber,
 * storytelling props, interior dressing, destructible swaps, distant horizon scenery,
 * and optional QA collision overlay) to a Three.js scene.
 */
export function attachWorldP02(scene, world, textures, low, seed = 11) {
  const data = buildWorldP02Data(world, seed);
  const group = new T.Group();
  group.name = 'P02_WorldLayers';
  scene.add(group);

  // 1. Seeded instanced grass clumps with wind + radial foot-contact bend (item 018).
  const bladeGeo = foliageGeometry(false,low);
  const grassUniforms = {
    uTime: { value: 0 },
    uPlayer: { value: new T.Vector3(944, 18, -964) },
  };
  const grassMat = new T.MeshLambertMaterial({ vertexColors:true, side: T.DoubleSide });
  grassMat.onBeforeCompile = (shader) => {
    shader.uniforms.uTime = grassUniforms.uTime;
    shader.uniforms.uPlayer = grassUniforms.uPlayer;
    shader.vertexShader =
      `uniform float uTime;\nuniform vec3 uPlayer;\n` + shader.vertexShader;
    shader.vertexShader = shader.vertexShader.replace(
      '#include <begin_vertex>',
      `#include <begin_vertex>
      vec4 wInst = instanceMatrix * vec4(0.0, 0.0, 0.0, 1.0);
      float tip = clamp(position.y / 0.38, 0.0, 1.0);
      float sway = sin(uTime * 1.9 + wInst.x * 0.43 + wInst.z * 0.37) * 0.075 * tip;
      vec2 bend = vec2(sway, sway*.5);
      vec2 away = wInst.xz - uPlayer.xz;
      float d = length(away);
      if (d < 1.5 && d > 0.001) {
        float push = (1.0 - d / 1.5) * 0.32 * tip;
        bend += normalize(away) * push;
        transformed.y *= (1.0 - 0.35 * (1.0 - d / 1.5) * tip);
      }
      mat2 basis = mat2(instanceMatrix[0].xz,instanceMatrix[2].xz);
      transformed.xz += transpose(basis) * bend / dot(basis[0],basis[0]);
      transformed *= 1.0-smoothstep(14.,20.,d);`,
    );
  };
  const attempts = low ? 84 : 172;
  const grassMesh = new T.InstancedMesh(bladeGeo, grassMat, 25*attempts);
  grassMesh.receiveShadow = !low;
  const updateGrass = meadow(world,data.isGrassExcluded,grassMesh,attempts,seed);
  const dummy = new T.Object3D();
  group.add(grassMesh);

  // 2. Grounded litter (stones, dry leaves, twigs — item 017).
  const stoneGeo = new T.DodecahedronGeometry(0.11, 0);
  const stoneMat = new T.MeshStandardMaterial({ color: 0x8b8678, roughness: 0.92 });
  const leafGeo = new T.BoxGeometry(0.18, 0.015, 0.12);
  const leafMat = new T.MeshStandardMaterial({ color: 0x7b6342, roughness: 0.95 });
  const stones = data.litter.filter((l) => l.kind === 'stone');
  const leaves = data.litter.filter((l) => l.kind !== 'stone');
  const stoneMesh = new T.InstancedMesh(stoneGeo, stoneMat, stones.length);
  stones.forEach((s, i) => {
    dummy.position.set(s.x, s.y + 0.025, -s.z);
    dummy.rotation.set(0, s.rot, 0);
    dummy.scale.set(s.scale, s.scale * 0.55, s.scale);
    dummy.updateMatrix();
    stoneMesh.setMatrixAt(i, dummy.matrix);
  });
  stoneMesh.instanceMatrix.needsUpdate = true;
  group.add(stoneMesh);

  const leafMesh = new T.InstancedMesh(leafGeo, leafMat, leaves.length);
  leaves.forEach((l, i) => {
    dummy.position.set(l.x, l.y + 0.012, -l.z);
    dummy.rotation.set(0, l.rot, 0);
    dummy.scale.setScalar(l.scale);
    dummy.updateMatrix();
    leafMesh.setMatrixAt(i, dummy.matrix);
  });
  leafMesh.instanceMatrix.needsUpdate = true;
  group.add(leafMesh);

  // 3. Understory shrubs & fallen timber logs (item 020).
  const shrubGeo = foliageGeometry(true,low);
  const shrubMat = new T.MeshStandardMaterial({ vertexColors:true, side:T.DoubleSide, roughness:.92 });
  const shrubMesh = new T.InstancedMesh(shrubGeo, shrubMat, data.understory.length);
  data.understory.forEach((s, i) => {
    dummy.position.set(s.x, s.y, -s.z);
    dummy.rotation.set(0, s.rot, 0);
    dummy.scale.set(s.scale, s.scale * 0.85, s.scale);
    dummy.updateMatrix();
    shrubMesh.setColorAt(i, new T.Color(s.biome === 'karst' ? 0x818243 : 0x517039).multiplyScalar(.8+s.scale*.28));
    shrubMesh.setMatrixAt(i, dummy.matrix);
  });
  shrubMesh.instanceMatrix.needsUpdate = true;
  group.add(shrubMesh);

  const logGeo = new T.CylinderGeometry(1, 1.08, 1, 8);
  logGeo.rotateZ(Math.PI / 2);
  const logMat = new T.MeshStandardMaterial({ color: 0x564335, roughness: 0.96 });
  const logMesh = new T.InstancedMesh(logGeo, logMat, data.fallenTimber.length);
  data.fallenTimber.forEach((l, i) => {
    dummy.position.set(l.x, l.y + l.radius * 0.7, -l.z);
    dummy.rotation.set(0, l.rot, 0);
    dummy.scale.set(l.len, l.radius, l.radius);
    dummy.updateMatrix();
    logMesh.setMatrixAt(i, dummy.matrix);
  });
  logMesh.instanceMatrix.needsUpdate = true;
  group.add(logMesh);

  // 4. Environmental storytelling & 50 m route sector dressing (items 024 & 025).
  const propGroup = new T.Group();
  propGroup.name = 'P02_StorytellingProps';
  group.add(propGroup);
  const matCache = new Map();
  const matBox = (color, roughness = 0.78) => {
    const key = `${color}:${roughness}`;
    if (!matCache.has(key)) matCache.set(key, new T.MeshStandardMaterial({ color, roughness }));
    return matCache.get(key);
  };
  const addBox = (parent, w, h, d, y, color, x = 0, z = 0) => {
    const m = new T.Mesh(new T.BoxGeometry(w, h, d), matBox(color));
    m.position.set(x, y, z);
    m.castShadow = !low;
    m.receiveShadow = true;
    parent.add(m);
    return m;
  };
  const storyNodes = [];
  for (const pr of data.storytellingProps) {
    const g = new T.Group();
    g.position.set(pr.x, pr.y, -pr.z);
    g.rotation.y = -pr.yaw;
    if (pr.kind === 'cone_pair') {
      const coneMat = matBox(0xd96b27, 0.55);
      for (const ox of [-0.55, 0.55]) {
        const cone = new T.Mesh(new T.ConeGeometry(0.18, 0.62, 10), coneMat);
        cone.position.set(ox, 0.31, 0);
        g.add(cone);
        addBox(g, 0.42, 0.05, 0.42, 0.025, 0x2a2f32, ox, 0);
      }
    } else if (pr.kind === 'luggage') {
      addBox(g, 0.68, 0.42, 0.28, 0.21, 0x6b4b38, 0, 0);
      addBox(g, 0.48, 0.3, 0.24, 0.15, 0x45585a, 0.56, 0.12);
    } else if (pr.kind === 'stretcher') {
      addBox(g, 0.62, 0.08, 1.95, 0.26, 0xbec4ba, 0, 0);
      for (const sx of [-0.31, 0.31]) addBox(g, 0.06, 0.06, 2.25, 0.24, 0x404a4f, sx, 0);
      for (const sz of [-0.75, 0.75]) addBox(g, 0.6, 0.22, 0.08, 0.11, 0x2b3336, 0, sz);
    } else if (pr.kind === 'sandbags') {
      for (let r = 0; r < 2; r++) {
        for (let c = -1; c <= 1; c++) {
          addBox(g, 0.62, 0.24, 0.36, 0.12 + r * 0.22, r ? 0x9b8e72 : 0x877b62, c * 0.64, 0);
        }
      }
    } else if (pr.kind === 'drum_cluster') {
      for (const [ox, oz, col] of [[0, 0, 0x3b5961], [0.68, 0.24, 0x7b4a33]]) {
        const drum = new T.Mesh(new T.CylinderGeometry(0.29, 0.29, 0.88, 12), matBox(col, 0.62));
        drum.position.set(ox, 0.44, oz);
        g.add(drum);
      }
    } else if (pr.kind === 'crate_stack') {
      addBox(g, 0.9, 0.68, 0.68, 0.34, 0x7c6042, 0, 0);
      addBox(g, 0.56, 0.46, 0.52, 0.91, 0x8f7150, 0.1, -0.04);
    } else if (pr.kind === 'notice') {
      addBox(g, 0.08, 1.85, 0.08, 0.92, 0x3b4448, -0.58, 0);
      addBox(g, 0.08, 1.85, 0.08, 0.92, 0x3b4448, 0.58, 0);
      addBox(g, 1.32, 0.9, 0.09, 1.48, 0xd8d1b5, 0, 0);
      addBox(g, 0.24, 0.24, 0.11, 1.5, 0x266253, -0.35, 0);
    } else {
      // culvert_marker — orange rescue stripe with reflector
      addBox(g, 0.14, 1.1, 0.14, 0.55, 0x525c5d, 0, 0);
      addBox(g, 0.16, 0.2, 0.16, 0.92, 0xd58834, 0, 0);
    }
    propGroup.add(g);
    storyNodes.push([pr, g]);
  }

  // 5. Functional interior furnishing (item 023).
  for (const fi of data.interiors) {
    const site = world.byId.get(fi.site);
    if (!site) continue;
    const g = new T.Group();
    g.position.set(site.x + fi.dx, site.y + fi.floor, -(site.z + fi.dz));
    const col = fi.kind === 'bed' ? 0x62736d : fi.kind === 'shelf' ? 0x4b5557 : 0x735941;
    addBox(g, fi.w, fi.h, fi.d, fi.h / 2, col);
    if (fi.kind === 'table') {
      // Cold soup bowls & ceramic patch cue
      for (const bx of [-0.26, 0.24]) {
        const bowl = new T.Mesh(new T.CylinderGeometry(0.11, 0.07, 0.08, 10), matBox(0xd9d2be, 0.4));
        bowl.position.set(bx, fi.h + 0.04, 0);
        g.add(bowl);
      }
    }
    group.add(g);
  }

  // 6. Destructible surface art swaps synced to state (item 026).
  const breakMeshes = new Map();
  for (const br of data.breakables) {
    const root = new T.Group();
    root.position.set(br.x, br.y, -br.z);
    const intact = new T.Group();
    const damaged = new T.Group();
    const broken = new T.Group();
    const color = br.material === 'glass' ? 0x89aab5 : br.material === 'fence' ? 0x5c4632 : 0x7c5e3f;
    const glassOpts = br.material === 'glass' ? { transparent: true, opacity: 0.48 } : {};

    const intactMesh = new T.Mesh(
      new T.BoxGeometry(br.w, br.h, br.d),
      new T.MeshStandardMaterial({ color, roughness: br.material === 'glass' ? 0.15 : 0.8, ...glassOpts }),
    );
    intactMesh.position.y = br.h / 2;
    intact.add(intactMesh);

    const dmgMesh = new T.Mesh(
      new T.BoxGeometry(br.w * 0.92, br.h * 0.65, br.d),
      new T.MeshStandardMaterial({ color, roughness: 0.85, ...glassOpts }),
    );
    dmgMesh.position.y = br.h * 0.32;
    damaged.add(dmgMesh);

    // Broken frame leaves the exact opening matching collision within 0 cm.
    for (const side of [-1, 1]) {
      const stub = new T.Mesh(
        new T.BoxGeometry(0.08, br.h, br.d),
        new T.MeshStandardMaterial({ color: 0x3f362d, roughness: 0.9 }),
      );
      stub.position.set(side * (br.openW / 2 + 0.04), br.h / 2, 0);
      broken.add(stub);
    }

    damaged.visible = false;
    broken.visible = false;
    root.add(intact, damaged, broken);
    group.add(root);
    breakMeshes.set(br.id, { spec: br, intact, damaged, broken });
  }

  // 7. Distant scenery — 360° layered karst ridges & settlement proxy silhouettes (item 028).
  // Kept safely inside camera.far (480 m) so zero clip-plane voids appear at any high point.
  const horizonGroup = new T.Group();
  horizonGroup.name = 'P02_DistantHorizon';
  scene.add(horizonGroup);
  const ringSegs = 72;
  for (const [radius, baseY, amp, color, seedOffset] of [
    [340, -18, 42, 0x8fa3a6, 0.3],
    [415, -24, 72, 0x798f96, 1.7],
  ]) {
    const geo = new T.BufferGeometry();
    const pts = [];
    const idx = [];
    for (let i = 0; i <= ringSegs; i++) {
      const a = (i / ringSegs) * Math.PI * 2;
      const ridge =
        baseY +
        amp * (0.52 + 0.28 * Math.sin(a * 5 + seedOffset) + 0.2 * Math.cos(a * 11 - seedOffset));
      pts.push(Math.cos(a) * radius, -65, Math.sin(a) * radius);
      pts.push(Math.cos(a) * radius, ridge, Math.sin(a) * radius);
      if (i < ringSegs) {
        const k = i * 2;
        idx.push(k, k + 1, k + 2, k + 2, k + 1, k + 3);
      }
    }
    geo.setAttribute('position', new T.Float32BufferAttribute(pts, 3));
    geo.setIndex(idx);
    geo.computeVertexNormals();
    const mesh = new T.Mesh(
      geo,
      new T.MeshBasicMaterial({ color, side: T.DoubleSide, fog: true }),
    );
    horizonGroup.add(mesh);
  }
  // Distant settlement proxy towers along the ridge ring
  const proxyGeo = new T.BoxGeometry(10, 18, 10);
  const proxyMat = new T.MeshBasicMaterial({ color: 0x6f8084, fog: true });
  const proxies = new T.InstancedMesh(proxyGeo, proxyMat, 14);
  for (let i = 0; i < 14; i++) {
    const a = (i / 14) * Math.PI * 2 + 0.22;
    const r = 325 + (i % 3) * 18;
    dummy.position.set(Math.cos(a) * r, -2 + (i % 4) * 3.5, Math.sin(a) * r);
    dummy.rotation.set(0, a, 0);
    dummy.scale.set(0.8 + (i % 3) * 0.4, 0.7 + (i % 2) * 0.6, 0.8 + (i % 3) * 0.3);
    dummy.updateMatrix();
    proxies.setMatrixAt(i, dummy.matrix);
  }
  proxies.instanceMatrix.needsUpdate = true;
  horizonGroup.add(proxies);

  // 8. QA collision overlay — lazily built only when `?collision` or debug toggle is used
  // so production cold start pays zero geometry/CPU overhead.
  const overlayGroup = new T.Group();
  overlayGroup.name = 'P02_CollisionOverlay';
  let overlayBuilt = false;
  const ensureOverlay = () => {
    if (overlayBuilt) return;
    overlayBuilt = true;
    const wireMat = new T.LineBasicMaterial({ color: 0xffd783 });
    const treeWireMat = new T.LineBasicMaterial({ color: 0x4de6a8 });
    const brkWireMat = new T.LineBasicMaterial({ color: 0xff5a4a });
    for (const w of world.walls) {
      const box = new T.BoxGeometry(w.w, w.level ? 1.8 : 2.2, w.d);
      const edges = new T.LineSegments(new T.EdgesGeometry(box), wireMat);
      const y = world.ground(w.x, w.z) + (w.level ? 3.9 : 1.1);
      edges.position.set(w.x, y, -w.z);
      overlayGroup.add(edges);
    }
    for (const t of world.trees) {
      const r = t.type === 'rocks' ? 1.5 : 0.22;
      const cyl = new T.CylinderGeometry(r, r, 3.0, 8);
      const edges = new T.LineSegments(new T.EdgesGeometry(cyl), treeWireMat);
      edges.position.set(t.x, t.y + 1.5, -t.z);
      overlayGroup.add(edges);
    }
    for (const br of data.breakables) {
      const edges = new T.LineSegments(
        new T.EdgesGeometry(new T.BoxGeometry(br.openW, br.openH, br.d + 0.04)),
        brkWireMat,
      );
      edges.position.set(br.x, br.y + br.openH / 2, -br.z);
      overlayGroup.add(edges);
    }
  };
  overlayGroup.visible =
    typeof window !== 'undefined' && new URLSearchParams(window.location.search).has('collision');
  if (overlayGroup.visible) ensureOverlay();
  scene.add(overlayGroup);

  function applyWorldDeltas(worldDeltas) {
    // A fresh game or a legacy save may have no delta log.
    const entries = worldDeltas?.entries ?? {};
    for (const [id, meshSet] of breakMeshes.entries()) {
      const rec = entries[id]?.BrokenSurface;
      const state = rec?.state ?? 'Intact';
      meshSet.spec.state = state;
      meshSet.intact.visible = state === 'Intact';
      meshSet.damaged.visible = state === 'Damaged';
      meshSet.broken.visible = state === 'Broken';
    }
  }

  const update = (p, height, state, ticks = 0) => {
    updateGrass(p);
    grassUniforms.uTime.value = ticks / 60;
    grassUniforms.uPlayer.value.set(p.x, height, -p.z);
    horizonGroup.position.set(p.x, height - 1.6, -p.z);
    for (const [pr, g] of storyNodes) {
      g.visible = Math.hypot(pr.x - p.x, pr.z - p.z) < (low ? 75 : 175);
    }
    applyWorldDeltas(state?.world_deltas);
  };

  if (typeof window !== 'undefined') {
    window.__p02Debug = {
      toggleCollision() {
        overlayGroup.visible = !overlayGroup.visible;
        if (overlayGroup.visible) ensureOverlay();
        return overlayGroup.visible;
      },
      setCollisionVisible(v) {
        overlayGroup.visible = Boolean(v);
        if (overlayGroup.visible) ensureOverlay();
      },
      getDataSummary() {
        return {
          grass: grassMesh.count,
          litter: data.litter.length,
          understory: data.understory.length,
          fallenTimber: data.fallenTimber.length,
          storytellingProps: data.storytellingProps.length,
          interiors: data.interiors.length,
          breakables: data.breakables.length,
          interactables: data.interactables.length,
          collisionVisible: overlayGroup.visible,
        };
      },
    };
  }

  return { data, update, applyWorldDeltas, overlayGroup, horizonGroup, grassUniforms };
}
