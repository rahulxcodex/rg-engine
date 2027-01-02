import { fieldImpacts } from './field-impacts.js';
import { deerSites } from './field-wildlife.js';
import { groundShade } from './groves.js';
import { bodyMotion } from './body-motion.js';
import { collisionEffects, treatmentProp } from './field-feedback.js';
import { handlingPose, resonance, weaponMotion } from './field-motion.js';
import { finishAsset } from './valley-finishes.js';
import { resolveWeaponProfile } from './weapon-profiles.js';
import { entrances, utilityEffects } from './field-render.js';
import { adaptiveSize } from './adaptive-size.js';
import {terrainSpacing} from './terrain-grid.js';
import { populateCampaign } from './neighborhood.js';
import { districtCast } from './district-cast.js';
import { inspectFitting, fittings, restoreFinish } from './weapon-fittings.js';
export { fittings };
import { streamDistricts, districtArt } from './district-art.js';
import { supportArm, seatArm } from './support-arm.js';
export { exposureAt } from './valley-exposure.js';
export { shelter } from './lighting-p01.js';
import { bindRifle, orientWeapon } from './rifle-animation.js';
import { contactShadow, axles, parkVehicle, bindWheels, centerVehicle, fitEquipment } from './fleet.js';
import { lighting, prepareMaterial } from './lighting-p01.js';
import { effects } from './effects-p01.js';
import { resolve } from './resolve-p01.js';
import { createDiagnostics } from './valley-diagnostics.js';
import {
  attachKtx2Loader,
  createAssetStream,
  getKtx2Policy,
  loadGlbWithKtx2Fallback,
  loadKtx2Manifest,
} from './asset-streaming.js';
import { createTreeBatches } from './tree-batches.js';
// glTF uses +Y up and -Z north. All simulation positions use metres north.
import { booth } from './booth.js';
export { stops, jobs } from './staging.js';
import { stage, jobs, stops } from './staging.js';
import { stagePhase45 } from './phase4-5-staging.js';
import { stagePhase67 } from './phase6-7-staging.js';
import { stagePhase89 } from './phase8-9-staging.js';
import { stagePhase10 } from './phase10-staging.js';
import { stageSideStories } from './side-stories-staging.js';
import { attachWorldP02 } from './world-p02.js';
import { sampleCameraOffsets } from './movement-p03.js';
import {
  ADS_FOV_DEG,
  HIP_FOV_DEG,
  blendAds,
  createHandlingController,
  createRecoilState,
  opticZeroPitchBallisticRad,
} from './combat-p04.js';
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

function createFeatheredDecalAlpha() {
  if (typeof document === 'undefined') return null;
  const W = 64;
  const H = 64;
  const canvas = document.createElement('canvas');
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');
  const img = ctx.createImageData(W, H);
  for (let y = 0; y < H; y++) {
    const v = Math.min(y / 10, (H - 1 - y) / 10, 1);
    const fy = v * v * (3 - 2 * v);
    for (let x = 0; x < W; x++) {
      const u = Math.min(x / 14, (W - 1 - x) / 14, 1);
      const fx = u * u * (3 - 2 * u);
      const alpha = Math.round(255 * fx * fy);
      const idx = (y * W + x) * 4;
      img.data[idx] = alpha;
      img.data[idx + 1] = alpha;
      img.data[idx + 2] = alpha;
      img.data[idx + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  const tex = new T.CanvasTexture(canvas);
  tex.wrapS = tex.wrapT = T.ClampToEdgeWrapping;
  tex.needsUpdate = true;
  return tex;
}

function terrain(scene, world, textures, low, options = {}) {
  const { ground, lanes } = world;
  const lodDebug = Boolean(options.lodDebug);
  const disableDecals = Boolean(options.disableDecals);
  const tiles = new Map();
  const grass = new T.MeshStandardMaterial({
    map: textures.forest_floor,
    normalMap: textures.forest_floor_normal ?? null,
    normalScale: new T.Vector2(.62,.62),
    roughnessMap: textures.forest_floor_roughness ?? null,
    vertexColors: true,
    roughness: 1,
  });
  // Blend a second rotated layer in world UVs. Carry the slope/shoulder
  // weight across LOD skirts, so exposed aggregate follows the land.
  if (!low && !lodDebug) {
    grass.onBeforeCompile = shader => {
      shader.uniforms.aggregate = {value:textures.gravel};
      shader.vertexShader = 'attribute float stone; varying float vStone;\n' +
        shader.vertexShader.replace('#include <begin_vertex>', '#include <begin_vertex>\nvStone = stone;');
      shader.fragmentShader = 'uniform sampler2D aggregate; varying float vStone;\n' +
        shader.fragmentShader.replace('#include <map_fragment>', `
          vec2 uv2nd = mat2(.79,.61,-.61,.79) * vMapUv;
          vec3 broad = texture2D(map,uv2nd*.37).rgb;
          vec3 soil = texture2D(map,vMapUv).rgb;
          vec3 gravel = texture2D(aggregate,uv2nd*1.65).rgb;
          float erosion = smoothstep(.04,.94,vStone + clamp(broad.g-.16,-.1,.18));
          diffuseColor.rgb *= mix(mix(soil,broad,.31),gravel,erosion);
        `);
    };
  }
  const roadAlpha = createFeatheredDecalAlpha();
  function createRoadEdgeAlpha() {
    if (typeof document === 'undefined') return null;
    const W = 32;
    const H = 8;
    const canvas = document.createElement('canvas');
    canvas.width = W;
    canvas.height = H;
    const ctx = canvas.getContext('2d');
    const img = ctx.createImageData(W, H);
    for (let x = 0; x < W; x++) {
      const u = x / (W - 1);
      const edge = Math.min(u / 0.14, (1 - u) / 0.14, 1);
      const alpha = Math.round(255 * edge * edge * (3 - 2 * edge));
      for (let y = 0; y < H; y++) {
        const idx = (y * W + x) * 4;
        img.data[idx] = alpha;
        img.data[idx + 1] = alpha;
        img.data[idx + 2] = alpha;
        img.data[idx + 3] = 255;
      }
    }
    ctx.putImageData(img, 0, 0);
    const tex = new T.CanvasTexture(canvas);
    tex.wrapS = T.ClampToEdgeWrapping;
    tex.wrapT = T.RepeatWrapping;
    tex.needsUpdate = true;
    return tex;
  }
  const roadEdgeAlpha = createRoadEdgeAlpha();
  const road = new T.MeshStandardMaterial({
    map: textures.asphalt,
    normalMap: textures.asphalt_normal ?? null,
    normalScale: new T.Vector2(.62,.62),
    roughnessMap: textures.asphalt_roughness ?? null,
    alphaMap: roadEdgeAlpha || null,
    transparent: Boolean(roadEdgeAlpha),
    vertexColors: true,
    side: T.DoubleSide,
    polygonOffset: true,
    polygonOffsetFactor: -2,
    polygonOffsetUnits: -4,
    depthWrite: !roadEdgeAlpha,
  });
  // Analytical ground normal prevents hard lighting seams across tile boundaries.
  function sampleGroundNormal(east, north, eps = 1.0) {
    const hx = ground(east + eps, north) - ground(east - eps, north);
    const hz = ground(east, north + eps) - ground(east, north - eps);
    // In Three.js world space: +X = east, +Y = up, -Z = north (so dH/dZ_three = -dH/dnorth).
    const nx = -hx / (2 * eps);
    const ny = 1.0;
    const nz = hz / (2 * eps);
    const len = Math.hypot(nx, ny, nz) || 1;
    return [nx / len, ny / len, nz / len];
  }
  // Stream road strips with the terrain. Keep the same end samples on both
  // sides of a tile boundary to avoid seams when a neighbour unloads.
  const roadTiles = new Map();
  for (const lane of lanes) {
    const steps = Math.ceil(lane.len / 3);
    let start = 0,
      key;
    for (let i = 0; i <= steps; i++) {
      const x = lane.x + (lane.dx * i) / steps,
        z = lane.z + (lane.dz * i) / steps;
      const next = Math.floor(x / 160) + 100 * Math.floor(z / 160);
      if (i && (next !== key || i === steps)) {
        if (!roadTiles.has(key)) roadTiles.set(key, []);
        roadTiles.get(key).push({ lane, start, end: i, steps });
        start = i;
      }
      key = next;
    }
  }
  const roadOffsets = [-4.0, -3.0, -1.5, 0, 1.5, 3.0, 4.0];
  function roadMesh(key) {
    const geometry = new T.BufferGeometry(),
      points = [],
      normals = [],
      colors = [],
      indices = [],
      uv = [];
    const stride = roadOffsets.length;
    for (const { lane: l, start, end, steps } of roadTiles.get(key)) {
      for (let i = start; i <= end; i++) {
        const k = points.length / 3;
        for (let o = 0; o < stride; o++) {
          const side = roadOffsets[o] * (l.width??8)/8;
          const x = l.x + (l.dx * i) / steps + (side * l.dz) / l.len,
            z = l.z + (l.dz * i) / steps - (side * l.dx) / l.len;
          const absSide = Math.abs(roadOffsets[o]);
          // Match valley.js world.roadHeight() crown formula exactly.
          const crown =
            absSide <= 3 ? 0.08 - 0.06 * (absSide / 3) * (absSide / 3) : 0.02 * Math.max(0, 1 - (absSide - 3));
          // U maps laterally [0..1] for feathered shoulder alpha, V scrolls continuously along world length.
          uv.push((roadOffsets[o] + 4.0) / 8.0, ((l.len * i) / steps) / 6);
          points.push(x, ground(x, z) + crown + (l.rise?.(i/steps)??0), -z);
          const n = sampleGroundNormal(x, z, 1.5);
          normals.push(n[0], n[1], n[2]);
          // Blend road center -> worn lane -> gravel shoulder -> soil edge.
          if (l.kind==='foot' || l.kind==='service') colors.push(1.35,1.07,0.78);
          else if (l.kind==='rail' || l.kind==='lift' || l.kind==='overhead') colors.push(0.6,0.65,0.68);
          else if (absSide >= 3.9) colors.push(0.68, 0.66, 0.56);
          else if (absSide >= 2.9) colors.push(0.76, 0.72, 0.62);
          else if (absSide === 0) colors.push(0.92, 0.9, 0.85);
          else colors.push(0.79, 0.79, 0.77);
        }
        if (i > start) {
          for (let o = 0; o < stride - 1; o++) {
            const a = k - stride + o,
              b = a + 1,
              c = k + o,
              d = c + 1;
            indices.push(a, b, c, c, b, d);
          }
        }
      }
    }
    geometry.setAttribute('position', new T.Float32BufferAttribute(points, 3));
    geometry.setAttribute('normal', new T.Float32BufferAttribute(normals, 3));
    geometry.setAttribute('color', new T.Float32BufferAttribute(colors, 3));
    geometry.setAttribute('uv', new T.Float32BufferAttribute(uv, 2));
    geometry.setIndex(indices);
    const mesh = new T.Mesh(geometry, road);
    mesh.receiveShadow = true;
    mesh.visible = !disableDecals;
    return mesh;
  }
  const liveRoads = new Map();
  const gravel = new T.MeshStandardMaterial({
    map: textures.gravel,
    normalMap: textures.gravel_normal ?? null,
    normalScale: new T.Vector2(.62,.62),
    roughnessMap: textures.gravel_roughness ?? null,
    alphaMap: roadAlpha || null,
    transparent: Boolean(roadAlpha),
    color: 0xa09477,
    side: T.DoubleSide,
    polygonOffset: true,
    polygonOffsetFactor: -1,
    polygonOffsetUnits: -2,
    depthWrite: !roadAlpha,
  });
  const decalMeshes = [];
  for (const site of world.sites) {
    if (!site.room) continue;
    const geo = new T.PlaneGeometry(2.1, 18.6, 2, 16);
    geo.rotateX(-Math.PI / 2);
    const pos = geo.attributes.position;
    for (let i = 0; i < pos.count; i++) {
      const x = site.x + pos.getX(i),
        z = site.z - 13 - pos.getZ(i);
      pos.setY(i, ground(x, z) + 0.032);
    }
    geo.computeVertexNormals();
    const m = new T.Mesh(geo, gravel);
    m.receiveShadow = true;
    m.position.set(site.x, 0, 13 - site.z);
    m.visible = !disableDecals;
    decalMeshes.push(m);
    scene.add(m);
  }
  const lodColors = [
    [1.15, 1.85, 1.05], // LOD 0 (near, ~2.5 m)
    [1.85, 1.65, 0.9], // LOD 1 (mid, 4 m)
    [1.05, 1.25, 1.95], // LOD 2 (far, 8 m)
  ];
  let shadeAt;
  function tile(x, z, lodLevel = 1) {
    shadeAt ??= groundShade(world);
    // Adaptive near sampling from source elevation (64 segs = 2.5 m near, 40 = 4 m mid, 20 = 8 m far).
    const segs = 160 / terrainSpacing(x, z, [2.5, 4, 8][lodLevel]);
    const geo = new T.PlaneGeometry(160, 160, segs, segs);
    geo.rotateX(-Math.PI / 2);
    const pos = geo.attributes.position,
      norms = geo.attributes.normal,
      stone = [],
      colors = [];
    for (let i = 0; i < pos.count; i++) {
      const east = x + pos.getX(i),
        north = z - pos.getZ(i),
        h = ground(east, north);
      pos.setY(i, h);
      const n = sampleGroundNormal(east, north, 1.25);
      norms.setXYZ(i, n[0], n[1], n[2]);
      // Continuous world-space XZ UVs eliminate rectangular texture transitions.
      geo.attributes.uv.setXY(i, east / 5, north / 5);
      if (lodDebug) {
        stone.push(0);
        const dbg = lodColors[lodLevel] ?? lodColors[1];
        colors.push(dbg[0], dbg[1], dbg[2]);
        continue;
      }
      // Sample local slope and moisture to blend soil/mud/gravel/grass coherently.
      const hx = ground(east + 2, north) - h;
      const hz = ground(east, north + 2) - h;
      const slope = Math.min(1, Math.hypot(hx, hz) / 1.4);
      const moisture =
        Math.max(0, 1 - Math.abs(east - 983) / 16) * Math.max(0, 1 - Math.abs(north - 975) / 22);
      const rd = world.roadDist(east, north);
      const shoulder = rd < 6.0 ? Math.max(0, 1 - Math.max(0, rd - 3.5) / 2.5) : 0;
      const c = 0.95 + 0.1 * Math.sin(east * 0.13 + north * 0.19) + 0.04 * Math.cos(east * 2 - north * 1.7);
      let r = 1.35 * c,
        g = 1.94 * c,
        b = 1.25 * c;
      // Blend toward karst rock/gravel on steep slopes and road shoulders.
      const rockMix = Math.min(1, slope * 0.85 + shoulder * 0.55);
      stone.push(rockMix);
      r = r * (1 - rockMix) + 1.45 * rockMix;
      g = g * (1 - rockMix) + 1.38 * rockMix;
      b = b * (1 - rockMix) + 1.18 * rockMix;
      // Darken damp mud near drainage cuts.
      const wetMix = Math.min(0.45, moisture * 0.45);
      r *= 1 - wetMix * 0.55;
      g *= 1 - wetMix * 0.5;
      b *= 1 - wetMix * 0.4;
      const shade=shadeAt(east,north);
      const meadow=(1-rockMix)*(.5+.5*Math.sin(east*.09+Math.cos(north*.2))*Math.cos(north*.115));
      colors.push(r*shade*(1-.32*meadow),g*shade*(1+.52*meadow),b*shade*(1+.18*meadow));
    }
    // Enforce explicit diagonal matching valley.js (SW, SE, NW / NE, NW, SE).
    const idx = [];
    const stride = segs + 1;
    for (let row = 0; row < segs; row++) {
      for (let col = 0; col < segs; col++) {
        const nw = row * stride + col;
        const ne = nw + 1;
        const sw = nw + stride;
        const se = sw + 1;
        idx.push(sw, se, nw, ne, nw, se);
      }
    }
    // Add downward skirts along all 4 borders so adjacent LOD tiers (64/40/20) never show cracks.
    const posArr = Array.from(pos.array);
    const normArr = Array.from(norms.array);
    const uvArr = Array.from(geo.attributes.uv.array);
    const skirtDepth = 0.8;
    const addSkirt = (ringIndices) => {
      const start = posArr.length / 3;
      for (let i = 0; i < ringIndices.length; i++) {
        const vi = ringIndices[i];
        posArr.push(pos.getX(vi), pos.getY(vi) - skirtDepth, pos.getZ(vi));
        normArr.push(norms.getX(vi), norms.getY(vi), norms.getZ(vi));
        uvArr.push(geo.attributes.uv.getX(vi), geo.attributes.uv.getY(vi));
        stone.push(stone[vi]);
        colors.push(colors[vi * 3], colors[vi * 3 + 1], colors[vi * 3 + 2]);
        if (i > 0) {
          const t0 = ringIndices[i - 1];
          const t1 = vi;
          const b0 = start + i - 1;
          const b1 = start + i;
          // The perimeter runs clockwise from above. Face the skirt outwards.
          idx.push(t0, t1, b0, t1, b1, b0);
        }
      }
    };
    const topEdge = [], bottomEdge = [], leftEdge = [], rightEdge = [];
    for (let c = 0; c <= segs; c++) {
      topEdge.push(c);
      bottomEdge.push(segs * stride + (segs - c));
    }
    for (let r = 0; r <= segs; r++) {
      rightEdge.push(r * stride + segs);
      leftEdge.push((segs - r) * stride);
    }
    addSkirt(topEdge);
    addSkirt(rightEdge);
    addSkirt(bottomEdge);
    addSkirt(leftEdge);
    geo.setAttribute('position', new T.Float32BufferAttribute(posArr, 3));
    geo.setAttribute('normal', new T.Float32BufferAttribute(normArr, 3));
    geo.setAttribute('uv', new T.Float32BufferAttribute(uvArr, 2));
    geo.setIndex(idx);
    geo.setAttribute('color', new T.Float32BufferAttribute(colors, 3));
    if (!low && !lodDebug) geo.setAttribute('stone', new T.Float32BufferAttribute(stone,1));
    const mesh = new T.Mesh(geo, grass);
    mesh.position.set(x, 0, -z);
    mesh.receiveShadow = true;
    mesh.userData.lodLevel = lodLevel;
    scene.add(mesh);
    return mesh;
  }
  let last,
    prevX = 944,
    prevZ = 964,
    lastDir = '0,0';
  return (p) => {
    const a = Math.floor(p.x / 160),
      b = Math.floor(p.z / 160);
    const vx = p.x - prevX,
      vz = p.z - prevZ;
    prevX = p.x;
    prevZ = p.z;
    const speed = Math.hypot(vx, vz);
    const dirX = speed > 0.05 ? Math.round(vx / speed) : 0;
    const dirZ = speed > 0.05 ? Math.round(vz / speed) : 0;
    const dirKey = `${dirX},${dirZ}`;
    if (last === a + b * 100 && lastDir === dirKey) return;
    last = a + b * 100;
    lastDir = dirKey;
    const live = new Map();
    const span = low ? 1 : 2;
    for (let i = a - span; i <= a + span; i++)
      for (let j = b - span; j <= b + span; j++) {
        live.set(`${i},${j}`, [i, j]);
      }
    // Preload next 2 cells ahead along travel direction (item 029).
    if (dirX || dirZ) {
      for (let step = 1; step <= 2; step++) {
        const pi = a + dirX * (span + step);
        const pj = b + dirZ * (span + step);
        live.set(`${pi},${pj}`, [pi, pj]);
      }
    }
    for (const [strKey, [i, j]] of live) {
      const roadKey = i + 100 * j;
      if (roadTiles.has(roadKey) && !liveRoads.has(strKey)) {
        const mesh = roadMesh(roadKey);
        scene.add(mesh);
        liveRoads.set(strKey, mesh);
      }
      const distCells = Math.max(Math.abs(i - a), Math.abs(j - b));
      const wantLod = distCells === 0 && !low ? 0 : distCells <= 1 ? 1 : 2;
      const existing = tiles.get(strKey);
      if (!existing || existing.userData.lodLevel !== wantLod) {
        if (existing) {
          scene.remove(existing);
          existing.geometry.dispose();
        }
        tiles.set(strKey, tile(i * 160 + 80, j * 160 + 80, wantLod));
      }
    }
    for (const [strKey, m] of tiles)
      if (!live.has(strKey)) {
        scene.remove(m);
        m.geometry.dispose();
        tiles.delete(strKey);
        const strip = liveRoads.get(strKey);
        if (strip) {
          scene.remove(strip);
          strip.geometry.dispose();
          liveRoads.delete(strKey);
        }
      }
  };
}

export async function renderer(canvas, world) {
  const gl = canvas.getContext('webgl2', { antialias: false });
  if (!gl) throw Error('WebGL 2 unavailable');
  const params = new URLSearchParams(globalThis.location?.search ?? '');
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const desktop = location.protocol==='karst:';
  const software = (info && /swiftshader|llvmpipe/i.test(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)));
  const low =
    (desktop ? localStorage.getItem('second-bell-graphics')==='low' : !params.has('high')) || params.has('low') ||
    software;
  const diagEnabled = params.has('diag');
  const lodDebug = params.has('loddebug');
  const disableDecals = params.has('nodecals');
  if (low) {
    canvas.width = 720;
    canvas.height = 360;
    gl.viewport(0, 0, canvas.width, canvas.height);
  }
  if (desktop) {
    canvas.width=Math.min(low?960:1920,Math.round(innerWidth*devicePixelRatio));
    canvas.height=Math.round(canvas.width*innerHeight/innerWidth);
  }
  const renderer = new T.WebGLRenderer({ canvas, context: gl });
  renderer.setSize(canvas.width, canvas.height, false);
  renderer.shadowMap.enabled = !low || params.has('shadows1024');
  renderer.shadowMap.type = T.PCFShadowMap;

  const loader = new GLTFLoader(),
    art = {};
  const ktx2Policy = getKtx2Policy(low);
  const ktx2State = await attachKtx2Loader(loader, renderer, { baseUrl: ktx2Policy.transcoderPath });
  const ktx2Available = ktx2State.enabled
    ? await loadKtx2Manifest(new URL('ktx2/ktx2_staging_report.json', import.meta.url).href)
    : new Set();
  const ktx2Config = { enabled: ktx2State.enabled, availableFiles: ktx2Available };
  const diag = createDiagnostics({ sampleIntervalSec: 0.5, enabled: diagEnabled });
  let clips;
  const riflePoses = new WeakMap();
  const loadRaw = async (name) => {
    const { scene, animations } = await loadGlbWithKtx2Fallback(loader, name, import.meta.url, ktx2Config);
    if (name === 'walker') clips = animations;
    if (name==='deer' || name.startsWith('districts/INF') || name.startsWith('districts/boss_')) scene.animations=animations;
    const weapon = /^(rifle|ic6[1-5]_|art(?:03|04|17)_|pistol)/.test(name);
    if (weapon) {
      restoreFinish(scene);
      orientWeapon(scene,name);
      riflePoses.set(scene, bindRifle(scene, animations));
    }
    scene.traverse((o) => {
      if (o.name.startsWith('COL_') || /^ART(09|11)_Door/.test(o.name)) o.visible = false;
      if (o.isMesh) {
        o.castShadow = true;
        o.receiveShadow = true;
        prepareMaterial(o.material, weapon || name === 'inez');
        if (low && !weapon && !['hatchback','van','pickup'].includes(name) && name !== 'FPSArms_V1_OliveField') {
          const m = o.material;
          o.material = new T.MeshLambertMaterial({
            name: m.name,
            color: m.color,
            map: m.map,
            normalMap: /Bark|P7_(Brick|Slate|Plaster|Limestone|Concrete)/.test(m.name) ? m.normalMap : null,
            side: m.side,
            transparent: m.transparent,
            opacity: m.opacity,
            alphaTest: m.alphaTest,
          });
        }
      }
    });
    finishAsset(scene, name, weapon);
    if (name === 'van' || name === 'pickup') fitEquipment(scene, name);
    return scene;
  };
  const load = async (name) => {
    const scene = await loadRaw(name);
    art[name] = scene;
    return scene;
  };
  const assetStream = createAssetStream({
    loadFn: loadRaw,
    maxConcurrent: low ? 2 : 4,
    prefetchSeconds: 2.0,
  });
  let catalogManifest = null;
  let splitCatalogRoot = null;
  const loadSplitCatalog = async () => {
    try {
      const res = await fetch(new URL('catalog_manifest.json', import.meta.url).href);
      if (!res?.ok) return;
      const manifest = await res.json();
      catalogManifest = manifest;
      const neededDistricts = new Set();
      let needHomes = false;
      for (const s of world.sites) {
        if (s.id === 'I01' || s.id === 'I1' || s.id === 'D4') continue;
        if (s.model?.startsWith('HOME_')) needHomes = true;
        else {
          const parts = (s.model ?? '').split('_');
          const code = (parts[1]?.[0] || s.id?.[0] || '').toUpperCase();
          if (code && manifest.districts?.[code]?.length) neededDistricts.add(code);
        }
      }
      const chunks = [];
      if (needHomes) chunks.push('districts/homes_shared');
      for (const code of [...neededDistricts].sort()) chunks.push(`districts/district_${code}`);
      if (!chunks.length) return;
      const root = new T.Group();
      root.name = 'SplitCatalogRoot';
      const settled = await Promise.allSettled(chunks.map((chunkName) => loadRaw(chunkName)));
      let loadedCount = 0;
      for (const r of settled) {
        if (r.status === 'fulfilled' && r.value) {
          root.add(r.value);
          loadedCount++;
        }
      }
      if (loadedCount > 0) splitCatalogRoot = root;
    } catch {
      splitCatalogRoot = null;
    }
  };
  await Promise.all([
    loadSplitCatalog(),
    ...[
      'pack-v1',
      'medkit-v1',
      'walker',
      'rifle',
      'art04_p15_sidearm_rigged',
      'FPSArms_V1_OliveField',
      'inez',
      'deni',
      'worker',
      'clinic',
      'cottage',
      'relay',
      'pine',
      'rocks',
      'birch',
      'hatchback',
      'van',
      'pickup',
    ].map(load),
  ]);
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(64, canvas.width / canvas.height, 0.06, 480);
  const textures = {};
  await Promise.all(
    ['forest_floor', 'asphalt', 'gravel']
      .flatMap(name => low ? [name] : [name, name+'_normal', name+'_roughness'])
      .map(async (name) => {
        const map = await new T.TextureLoader().loadAsync(new URL(name + '.jpg', import.meta.url).href);
        map.wrapS = map.wrapT = T.RepeatWrapping;
        if (!/_(normal|roughness)$/.test(name)) map.colorSpace = T.SRGBColorSpace;
        map.anisotropy = 4;
        textures[name] = map;
      }),
  );
  const bakedCrownAtlas = await new T.TextureLoader()
    .loadAsync(new URL('crown-atlas.png', import.meta.url).href)
    .catch(() => null);
  const updateCast = districtCast(scene, world);
  const updateDistrict = districtArt(
    scene,
    world,
    (name, meta) => assetStream.request(name, meta?.owner ?? 'district', { x: meta?.x ?? 0, z: meta?.z ?? 0 }),
    (name, owner) => assetStream.release(name, owner),
  );
  const updateTerrain = terrain(scene, world, textures, low, { lodDebug, disableDecals });
  const findCatalogObject = (root, s) => {
    if (!root) return null;
    const direct = root.getObjectByName(s.model);
    if (direct) return direct;
    const prefix = 'BLDG_' + s.id + '_';
    for (const child of root.children) {
      if (child.name.startsWith(prefix)) return child;
      if (child.name !== 'SplitCatalogRoot' && child.children?.length) {
        const nested = child.children.find((o) => o.name.startsWith(prefix));
        if (nested) return nested;
      }
    }
    return null;
  };
  const buildings = [];
  for (const s of world.sites) {
    let model;
    if (s.id === 'I01') model = art.cottage;
    else if (s.id === 'I1') model = art.clinic;
    else if (s.id === 'D4') {
      model = art.relay.getObjectByName('BLDG_D4_Master_relay');
    } else {
      let source = findCatalogObject(splitCatalogRoot, s);
      if (!source) {
        if (!art.catalog) await load('catalog');
        source = findCatalogObject(art.catalog, s);
      }
      if (!source) throw Error('Missing building ' + s.model);
      model = source.clone();
      if (s.room) model.scale.set(s.w / s.size[0], 1, s.d / s.size[1]);
    }
    model.position.set(s.x, s.y, -s.z);
    if (!s.room) {
      const size = new T.Box3().setFromObject(model).getSize(new T.Vector3());
      s.hx = Math.min(size.x / 2, 12);
      s.hz = Math.min(size.z / 2, 9);
    }
    scene.add(model);
    model.userData.damageSite = s.id;
    buildings.push(model);
  }
  const streamDistrict=streamDistricts(scene,world,buildings,assetStream);
  populateCampaign(T, scene, world);
  world.herd=deerSites(world);
  const updateImpacts=fieldImpacts(scene,world.herd,await load('deer'));
  const updateDoors = entrances(scene,world.doors);
  const updateUtilities = utilityEffects(scene,loadRaw);
  // Per-species instanced tree batches in 32 m cells with crown-atlas impostors & 8 m hysteresis.
  const treeBatches = createTreeBatches(T, scene, world, art, { low, bakedCrownAtlas });
  const cars = [art.hatchback, art.van, art.pickup].map(centerVehicle);
  const roll = cars.map(bindWheels);
  cars.forEach(contactShadow);
  scene.add(...cars);
  const pieces = world.fragments.map((f) => {
    const gem = new T.Mesh(
      new T.OctahedronGeometry(0.19),
      new T.MeshStandardMaterial({ color: 0x162937, emissive: 0xc38535 }),
    );
    gem.position.set(f.x, f.y + 0.85, -f.z);
    scene.add(gem);
    return gem;
  });
  const dispatch = booth(art.worker);
  // The master stages the rig in a lineup, 3.3 metres left of its gameplay origin.
  art.walker.getObjectByName('INF01_Walker_Rig').position.x = 0;
  const weaponScene = new T.Scene();
  const collision=collisionEffects(scene);
  const treatment=treatmentProp(weaponScene,art['medkit-v1']);
  const inspection = inspectFitting(load, weaponScene);
  let gun = art.rifle;
  const support = supportArm(art.FPSArms_V1_OliveField);
  const grip = support.clone();
  grip.scale.x = -1;
  weaponScene.add(support,grip);
  const heldModels = new Map([['rifle',gun],['art04_p15_sidearm_rigged',art.art04_p15_sidearm_rigged]]);
  const pending = new Set();
  const retryAfter = new Map();
  const updateResonance = resonance(scene,world);
  let drawStart = -30, stowing = false, lastFight, heldId;
  function streamWeapon(encounter) {
    if (lastFight !== encounter) {
      lastFight = encounter;
      drawStart = -30;
    }
    stowing = false;
    const profile = resolveWeaponProfile(encounter.weaponId);
    const name = low ? profile.model : profile.heroModel;
    if (!heldModels.has(name) && !pending.has(name) && !(retryAfter.get(name) > encounter.ticks)) {
      pending.add(name);
      // Keep inspection and field poses independent, including their animation mixers.
      loadRaw(name).then(model => heldModels.set(name,model)).catch(error => {
        retryAfter.set(name,encounter.ticks+600);
        console.warn('Weapon model unavailable',name,error);
      }).finally(() => pending.delete(name));
    }
    const next = heldModels.get(name) ?? (profile.model === 'rifle' ? art.rifle : null);
    const sinceSwap = encounter.ticks - encounter.swapTick;
    if (next !== gun && sinceSwap >= 0 && sinceSwap < 6 && !encounter.shot && !encounter.reload) {
      stowing = true;
      drawStart = encounter.swapTick;
      return true;
    }
    if (!next) return false;
    if (next !== gun) {
      weaponScene.remove(gun);
      gun = next;
      drawStart = heldId === encounter.weaponId ? -30 : encounter.ticks;
      weaponScene.add(gun);
    }
    // A streamed proxy upgrade or a quick shot must not hide the firing weapon.
    if (encounter.shot || encounter.reload) drawStart = -30;
    heldId = encounter.weaponId;
    return true;
  }
  const flash = new T.PointLight(0xffbb69,0,1.6);
  flash.position.set(0.08,0.12,-0.9);
  weaponScene.add(flash);
  const weaponCamera = new T.PerspectiveCamera(58, camera.aspect, 0.025, 3);
  // Dedicated weapon key, cool rim, and fill lights keep AR-30 receiver & sights legible
  // across shade, bright sky, and night without washing out world exposure.
  const key = new T.DirectionalLight(0xffecd2, 2.2);
  key.position.set(-1.2, 2.8, -1.8);
  const rim = new T.DirectionalLight(0x9ec8ff, 1.35);
  rim.position.set(1.8, 1.4, -2.4);
  const fill = new T.DirectionalLight(0xc7e1ff, 1.45);
  fill.position.set(2, 1, 2);
  weaponScene.add(gun, fill, key, rim, new T.HemisphereLight(0xe7f2ff, 0x8e8f88, 1.65));
  const actors = [];
  const updateStage = stage(scene, world, art, clips, actors, assetStream);
  const updatePhase45 = stagePhase45(scene, world);
  const updatePhase67 = stagePhase67(scene, world);
  const updatePhase89 = stagePhase89(scene, world);
  const updatePhase10 = stagePhase10(scene, world);
  const updateSideStories = stageSideStories(scene, world);
  const sky = lighting(scene, camera, world, low);
  const fx = effects(scene, camera, world);
  const drawWorld = resolve(renderer, scene, camera, sky.lights, world, low);
  const probes = low
    ? []
    : ['I1', 'I01']
        .map((id) => {
          const site = world.byId.get(id);
          if (!site) return null;
          const target = new T.WebGLCubeRenderTarget(128, {
            generateMipmaps: true,
            minFilter: T.LinearMipmapLinearFilter,
          });
          const probe = new T.CubeCamera(0.12, 100, target);
          probe.position.set(site.x, site.y + 1.7, -site.z);
          return { site, probe, target };
        })
        .filter(Boolean);
  let outside;
  function reflections(day) {
    if (!outside) {
      outside = new T.WebGLCubeRenderTarget(low ? 32 : 128, {
        generateMipmaps: true,
        minFilter: T.LinearMipmapLinearFilter,
      });
      const capture = new T.CubeCamera(0.12, 150, outside);
      capture.position.copy(camera.position);
      capture.position.y += 12;
      capture.update(renderer, scene);
      weaponScene.environment = outside.texture;
    }
    if (low) {
      weaponScene.environmentIntensity = 0.32 + day*0.55;
      return;
    }
    scene.environment = outside.texture;
    scene.environmentIntensity = weaponScene.environmentIntensity = 0.22 + day * 0.55;
    for (const entry of probes) {
      const { site, probe, target } = entry;
      if (
        Math.abs(camera.position.x - site.x) > site.w / 2 ||
        Math.abs(camera.position.z + site.z) > site.d / 2
      )
        continue;
      if (!entry.ready) {
        probe.update(renderer, scene);
        entry.ready = true;
      }
      scene.environment = target.texture;
    }
  }
  const p02 = attachWorldP02(scene, world, textures, low);
  const noBob = params.has('nobob');
  const camCfg = noBob
    ? { bobEnabled: false, bobScale: 0, breathScale: 0, impulseScale: 0 }
    : { bobEnabled: true, bobScale: 1, breathScale: 1, impulseScale: 1 };
  const motion = weaponMotion();
  const recoilRig = createRecoilState(0.25, 0.15);
  const handlingRig = createHandlingController(0.22);
  const opticZeroPitch = opticZeroPitchBallisticRad(0.06, 50, 850);
  let adsWeight = 0;
  let lastViewTick;
  let lastMuzzle;
  let diagEl = null;
  if (diagEnabled && typeof document !== 'undefined') {
    diagEl = document.createElement('pre');
    diagEl.id = 'valley-diag';
    diagEl.style.cssText =
      'position:fixed;left:8px;top:8px;z-index:999;margin:0;padding:6px 8px;background:#0c191ee8;color:#b8f0d8;font:11px/1.35 monospace;pointer-events:none;border:1px solid #486b66';
    document.body.appendChild(diagEl);
  }
  let prevPx = 944,
    prevPz = 964,
    prevSec = 0;
  globalThis.__valleyDiag = () => ({
    latest: diag.latest(),
    history: diag.history(),
    streaming: assetStream.stats(),
    ktx2: { enabled: ktx2State.enabled, reason: ktx2State.reason ?? null, policy: ktx2Policy },
    flags: { low, lodDebug, disableDecals, diagEnabled },
  });
  if (typeof window !== 'undefined') {
    window.addEventListener('beforeunload', () => treeBatches.dispose(), { once: true });
  }
  let bufferWidth=canvas.width;
  function resize(w,h) {
    bufferWidth=w;
    if (desktop) h=Math.max(1,Math.round(w*innerHeight/innerWidth));
    for (const lens of [camera,weaponCamera]) {
      lens.aspect=w/h;
      lens.updateProjectionMatrix();
    }
    drawWorld.resize(w,h);
  }
  if (desktop) window.addEventListener('resize',()=>resize(bufferWidth,canvas.height));
  const adapt = adaptiveSize(canvas.width, resize);
  return (p, height, state, encounter, intro, seconds = 0, combatEffect = null, frameMs = 0) => {
    adapt(frameMs);
    const ready = encounter && streamWeapon(encounter);
    const opening = [1, 2].includes(state.mission);
    if (opening && encounter && !state.travel.opening.dispatch_seen) return dispatch(renderer, intro);
    const dt = Math.max(1 / 60, seconds - prevSec);
    if (Math.hypot(p.x - prevPx, p.z - prevPz) > 120) {
      assetStream.bumpGeneration();
    }
    assetStream.setView(p, { x: (p.x - prevPx) / dt, z: (p.z - prevPz) / dt });
    prevPx = p.x;
    prevPz = p.z;
    prevSec = seconds;
    updateStage(p, encounter, state.travel.opening);
    updatePhase45(p, state, seconds);
    updatePhase67(p, state, seconds);
    updatePhase89(p, state, seconds);
    updatePhase10(p, state, seconds);
    updateSideStories(p, state, seconds);
    const { occupied, parked } = state.travel;
    updateTerrain(p);
    updateDistrict(p, seconds, state);
    const job = jobs[encounter?.job];
    const objective = job?.tasks[state.travel.opening.jobs[encounter?.job]] ?? stops[state.travel.opening.step];
    const cue = encounter?.cues?.[0];
    const speakingAt = cue && (stops.find(q=>q.id===cue.id) ?? job?.tasks.find(q=>q.id===cue.id));
    const station = speakingAt ?? objective;
    const name = job?.giver ?? (station?.line ?? cue?.text)?.match(/(?:^|\n)(Bo|Ota|Deni|Yara|Inez) · /)?.[1];
    const contact = name && station && (job?.after || (state.mission>=5 && state.mission<=12)) ?
      {name,x:station.x,z:station.z} : null;
    const castEnv = {
      low,
      lowLight: Boolean(state.travel?.night || state.mission >= 39),
      mode: occupied === null && (p.speed ?? 0) > 0.15 ? 'traversal' : cue ? 'conversation' : 'idle',
      paActive: Boolean(cue?.text?.includes('PA')),
      admitted: Boolean(state.decisions?.VOICE),
      rescued: Boolean(state.mission >= 2),
    };
    updateCast(p, seconds, p.local?.campaign, contact, cue, castEnv);
    world.neighborhood?.updateLod?.(p, low ? 140 : 220);
    const viewTick = Math.round(seconds * 60);
    const elapsedTicks = lastViewTick === undefined ? 1 : Math.max(0, viewTick - lastViewTick);
    lastViewTick = viewTick;
    p02.update(p, height, state, viewTick);
    let visibleBuildings = 0;
    for (const model of buildings) {
      model.visible = Math.hypot(model.position.x - p.x, -model.position.z - p.z) < (low ? 130 : 360);
      if (model.visible) visibleBuildings++;
    }
    streamDistrict(p);
    updateDoors(p,elapsedTicks);
    updateUtilities(encounter,p.local?.utility);
    treeBatches.update(p,seconds);
    updateImpacts(encounter,p);
    cars.forEach((car, i) => {
      const v = parked[i];
      car.visible = Math.hypot(p.x - v.x, p.z - v.z) < (low ? 65 : 240);
      if (!car.visible) return;
      parkVehicle(car, v, axles[i], world.roadHeight, occupied === i ? p.deck : 0);
      roll[i](state.vehicles[i].km);
    });
    pieces.forEach(
      (m, i) => (m.visible = !(opening && encounter && i === 0) && !state.fragments.includes(world.fragments[i].index)),
    );
    const back = occupied === null ? 0 : 6.8;
    const adsTarget = back === 0 && encounter && p.ads ? 1 : 0;
    adsWeight += (adsTarget - adsWeight) * (1 - 0.78 ** elapsedTicks);
    if (Math.abs(adsWeight - adsTarget) < 0.002) adsWeight = adsTarget;
    const targetFov = blendAds(HIP_FOV_DEG, ADS_FOV_DEG, adsWeight);
    if (Math.abs(camera.fov - targetFov) > 0.01) {
      camera.fov = targetFov;
      camera.updateProjectionMatrix();
    }
    const body=bodyMotion(p.local,viewTick);
    collision(p.local?.blast,viewTick);
    const camOff =
      back === 0
        ? sampleCameraOffsets(viewTick, p.speed ?? 0, 0, camCfg)
        : { yM: 0, rollRad: 0, pitchRad: 0 };
    camera.position.set(
      p.x - back * Math.sin(p.yaw),
      height + (noBob ? 0 : body.y) + (back ? 2.4 : camOff.yM),
      -p.z + back * Math.cos(p.yaw),
    );
    camera.rotation.set((back ? -0.32 : p.pitch + camOff.pitchRad) + (noBob ? 0 : body.pitch),
      -p.yaw, camOff.rollRad + (noBob ? 0 : body.roll), 'YXZ');
    const castKick = updateResonance(p.local,encounter,camera);
    const weather = sky.update(seconds, actors);
    key.intensity = 1.15 + 1.1 * weather.day;
    rim.intensity = 0.85 + 0.55 * (1 - weather.day) + 0.35 * weather.day;
    // The unbundled encounter owns the transient WeakMap. Use its event identity
    // so a shot survives skipped render frames without being emitted twice.
    const muzzle = combatEffect?.lastMuzzle;
    const fired = muzzle && muzzle !== lastMuzzle;
    if (muzzle) lastMuzzle = muzzle;
    if (fired && !combatEffect.skipMark) fx.fire(seconds);
    flash.intensity = fired ? 1.8 : flash.intensity * 0.32 ** elapsedTicks;
    fx.update(weather);
    // Avoid six extra world renders on the first playable frame under CPU rasterization.
    if (!software) reflections(weather.day);
    drawWorld(weather);
    const worldCalls = drawWorld.worldCalls ?? 0;
    const worldTriangles = drawWorld.worldTriangles ?? 0;
    const showing = inspection(opening && encounter ? null : p.local?.inspection, viewTick);
    treatment(p.local?.item?.id,ready && !showing ? body.use : 0,viewTick);
    gun.visible = support.visible = !showing;
    grip.visible = false;
    let weaponCalls = 0;
    let weaponTriangles = 0;
    if (showing) {
      renderer.autoClear = false;
      renderer.clearDepth();
      renderer.render(weaponScene, weaponCamera);
      weaponCalls += renderer.info?.render?.calls ?? 0;
      weaponTriangles += renderer.info?.render?.triangles ?? 0;
      renderer.autoClear = true;
    }
    if (ready && !showing) {
      // Advance skipped simulation steps before applying a newly observed shot.
      for (let i = 1; i < Math.min(elapsedTicks, 60); i++) {
        recoilRig.tick();
        handlingRig.tick();
      }
      if (fired) {
        recoilRig.applyShot(0.095, 0.012, encounter.ticks, 1.0);
      }
      if (elapsedTicks) recoilRig.tick();
      handlingRig.requestState(encounter.reload > 0 ? 'Reloading' : 'Ready');
      if (elapsedTicks) handlingRig.tick();
      riflePoses.get(gun)(encounter);
      const reload = Math.sin(Math.PI * Math.min(1,encounter.reload / (encounter.reloadDuration || 96)));
      const move = motion(p, elapsedTicks, heldId, fired, adsWeight);
      const stride = move.stride * (1-adsWeight) * (1-reload);
      const cycle = move.phase;
      const sway = stride * Math.sin(cycle);
      const compact = ['IC12','IC16','IC61'].includes(heldId);
      const pose = handlingPose(encounter, compact, drawStart, stowing, p.local?.shoveTick);
      const longStock = ['IC13','IC63','IC64'].includes(heldId);
      gun.position.set(
        blendAds(compact ? 0.145 : 0.204, 0.0, adsWeight) + sway*.012 + move.yaw*.32 + pose.x,
        blendAds(compact ? -0.155 : -0.21, compact ? -0.065 : -0.145, adsWeight) + pose.y - body.lower - .075*castKick - stride*Math.cos(cycle*2)*0.007 + Math.sin(encounter.ticks * 0.04) * 0.003 * (1 - adsWeight),
        blendAds(compact ? -0.44 : -0.33, compact ? -0.4 : -0.26, adsWeight) - (longStock ? 0.15 : 0) + move.pull + pose.z,
      );
      gun.rotation.set(
        0.095 + opticZeroPitch * adsWeight + move.angle + move.pitch + pose.pitch - body.tilt - .14*castKick,
        blendAds(0.18, 0.0, adsWeight) + recoilRig.weaponYawRad * (1-.6*adsWeight) + move.yaw + pose.yaw,
        pose.roll - move.yaw*.65 - move.angle*.14 - sway*0.022 - .28*castKick,
      );
      seatArm(support, gun, encounter.reload, encounter.reloadDuration, castKick, pose);
      const extend=Math.max(body.reach,body.use);
      if (extend>0) {
        support.visible=true;
        support.position.lerp(new T.Vector3(-.13,-.122,body.use>0 ? -.33 : -.55),extend);
        support.rotateZ(-.48*extend);
      }
      grip.visible = compact;
      if (compact) {
        grip.quaternion.copy(gun.quaternion);
        grip.position.set(0.018,-0.022,0.005).applyQuaternion(gun.quaternion).add(gun.position);
      }
      renderer.autoClear = false;
      renderer.clearDepth();
      renderer.render(weaponScene, weaponCamera);
      weaponCalls += renderer.info?.render?.calls ?? 0;
      weaponTriangles += renderer.info?.render?.triangles ?? 0;
      renderer.autoClear = true;
    }
    if (diagEnabled || seconds < 1) {
      const treeCounts = treeBatches.counts();
      const activeCast = actors.filter((a) => a.visible).length;
      const snap = diag.sample({
        seconds,
        renderer: {
          domElement: renderer.domElement,
          info: {
            memory: renderer.info?.memory,
            render: {
              calls: worldCalls + weaponCalls,
              triangles: worldTriangles + weaponTriangles,
            },
          },
        },
        scene,
        weaponScene,
        renderTargets: drawWorld.renderTargets ?? [],
        envProbes: outside ? [outside, ...probes] : probes,
        shadowMaps: sky.lights.map((l) => l.shadow).filter(Boolean),
        liveTrees: treeCounts.liveTrees,
        impostorTrees: treeCounts.impostorTrees,
        visibleBuildings,
        activeCast,
        streaming: assetStream.stats(),
        low,
      });
      if (diagEl && snap) {
        const mib = (b) => (b / 1048576).toFixed(1);
        diagEl.textContent =
          `${snap.preset.toUpperCase()} ${snap.renderBuffer.width}x${snap.renderBuffer.height} | calls ${snap.rendererInfo.calls} tris ${snap.rendererInfo.triangles}\n` +
          `trees ${snap.counts.liveTrees}/${snap.counts.impostorTrees}imp bldg ${snap.counts.visibleBuildings} cast ${snap.counts.activeCast} tex ${snap.counts.textureSourceCount}\n` +
          `estMiB geo:${mib(snap.bytes.geometryBufferBytes)} tex:${mib(snap.bytes.textureBytes)} wp:${mib(snap.bytes.weaponMapBytes)} probe:${mib(snap.bytes.environmentProbeBytes)} shd:${mib(snap.bytes.shadowAndDepthBytes)} cmp:${mib(snap.bytes.compositorBytes)} | drv:${snap.bytes.driverStatus}`;
      }
    }
  };
}
