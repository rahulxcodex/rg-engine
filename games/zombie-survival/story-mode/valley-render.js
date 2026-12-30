import { populateCampaign } from './neighborhood.js';
import { districtCast } from './district-cast.js';
import { inspectFitting, fittings } from './weapon-fittings.js';
export { fittings };
import { districtArt } from './district-art.js';
import { supportArm, seatArm } from './support-arm.js';
export { exposureAt } from './valley-exposure.js';
import { bindRifle } from './rifle-animation.js';
import { bindWheels, centerVehicle } from './fleet.js';
import { lighting, prepareMaterial } from './lighting-p01.js';
import { effects } from './effects-p01.js';
import { resolve } from './resolve-p01.js';
// glTF uses +Y up and -Z north. All simulation positions use metres north.
import { booth } from './booth.js';
import { stage } from './staging.js';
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

function terrain(scene, world, textures, low) {
  const { ground, lanes } = world;
  const tiles = new Map();
  const grass = new T.MeshStandardMaterial({
    map: textures.forest_floor,
    vertexColors: true,
    roughness: 1,
  });
  const road = new T.MeshStandardMaterial({
    map: textures.asphalt,
    vertexColors: true,
    side: T.DoubleSide,
    polygonOffset: true,
    polygonOffsetFactor: -2,
    polygonOffsetUnits: -4,
  });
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
  const roadOffsets = [-4, -3, 0, 3, 4];
  function roadMesh(key) {
    const geometry = new T.BufferGeometry(),
      points = [],
      colors = [],
      indices = [],
      uv = [];
    const stride = roadOffsets.length;
    for (const { lane: l, start, end, steps } of roadTiles.get(key)) {
      for (let i = start; i <= end; i++) {
        const k = points.length / 3;
        for (let o = 0; o < stride; o++) {
          const side = roadOffsets[o];
          const x = l.x + (l.dx * i) / steps + (side * l.dz) / l.len,
            z = l.z + (l.dz * i) / steps - (side * l.dx) / l.len;
          const isShoulder = Math.abs(side) > 3;
          const crown = Math.abs(side) === 0 ? 0.08 : isShoulder ? 0.005 : 0.025;
          uv.push(x / 6, z / 6);
          points.push(x, ground(x, z) + crown, -z);
          // Wear stripe in center, gravel tint on outer shoulders.
          if (isShoulder) colors.push(0.72, 0.67, 0.56);
          else if (Math.abs(side) === 0) colors.push(0.92, 0.9, 0.85);
          else colors.push(0.78, 0.78, 0.76);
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
    geometry.setAttribute('color', new T.Float32BufferAttribute(colors, 3));
    geometry.setAttribute('uv', new T.Float32BufferAttribute(uv, 2));
    geometry.setIndex(indices);
    geometry.computeVertexNormals();
    const mesh = new T.Mesh(geometry, road);
    mesh.receiveShadow = true;
    return mesh;
  }
  const liveRoads = new Map();
  const gravel = new T.MeshStandardMaterial({
    map: textures.gravel,
    color: 0xa09477,
    side: T.DoubleSide,
  });
  for (const site of world.sites) {
    if (!site.room) continue;
    const geo = new T.PlaneGeometry(1.65, 18, 1, 12);
    geo.rotateX(-Math.PI / 2);
    const pos = geo.attributes.position;
    for (let i = 0; i < pos.count; i++) {
      const x = site.x + pos.getX(i),
        z = site.z - 13 - pos.getZ(i);
      pos.setY(i, ground(x, z) + 0.035);
      geo.attributes.uv.setXY(i, x / 2, z / 2);
    }
    const m = new T.Mesh(geo, gravel);
    m.receiveShadow = true;
    m.position.set(site.x, 0, 13 - site.z);
    scene.add(m);
  }
  function tile(x, z) {
    const segs = 40;
    const geo = new T.PlaneGeometry(160, 160, segs, segs);
    geo.rotateX(-Math.PI / 2);
    const pos = geo.attributes.position,
      colors = [];
    for (let i = 0; i < pos.count; i++) {
      const east = x + pos.getX(i),
        north = z - pos.getZ(i),
        h = ground(east, north);
      pos.setY(i, h);
      // Sample local slope and moisture to blend soil/mud/gravel/grass coherently.
      const hx = ground(east + 2, north) - h;
      const hz = ground(east, north + 2) - h;
      const slope = Math.min(1, Math.hypot(hx, hz) / 1.4);
      const moisture =
        Math.max(0, 1 - Math.abs(east - 983) / 16) * Math.max(0, 1 - Math.abs(north - 975) / 22);
      const rd = world.roadDist(east, north);
      const shoulder = rd < 5.5 ? Math.max(0, 1 - Math.max(0, rd - 3.5) / 2.0) : 0;
      const c = 0.95 + 0.1 * Math.sin(east * 0.13 + north * 0.19) + 0.04 * Math.cos(east * 2 - north * 1.7);
      geo.attributes.uv.setXY(i, east / 5, north / 5);
      let r = 1.35 * c,
        g = 2.45 * c,
        b = 1.25 * c;
      // Blend toward karst rock/gravel on steep slopes and road shoulders.
      const rockMix = Math.min(1, slope * 0.85 + shoulder * 0.55);
      r = r * (1 - rockMix) + 1.45 * rockMix;
      g = g * (1 - rockMix) + 1.38 * rockMix;
      b = b * (1 - rockMix) + 1.18 * rockMix;
      // Darken damp mud near drainage cuts.
      const wetMix = Math.min(0.45, moisture * 0.45);
      r *= 1 - wetMix * 0.55;
      g *= 1 - wetMix * 0.5;
      b *= 1 - wetMix * 0.4;
      colors.push(r, g, b);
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
    geo.setIndex(idx);
    geo.setAttribute('color', new T.Float32BufferAttribute(colors, 3));
    geo.computeVertexNormals();
    const mesh = new T.Mesh(geo, grass);
    mesh.position.set(x, 0, -z);
    mesh.receiveShadow = true;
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
      if (!tiles.has(strKey)) tiles.set(strKey, tile(i * 160 + 80, j * 160 + 80));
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
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const low = !new URLSearchParams(location.search).has('high') ||
    (info && /swiftshader|llvmpipe/i.test(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)));
  if (low) {
    canvas.width = 720;
    canvas.height = 360;
    gl.viewport(0, 0, canvas.width, canvas.height);
  }
  const loader = new GLTFLoader(),
    art = {};
  let clips;
  const riflePoses = new Map();
  const load = async (name) => {
    const { scene, animations } = await loader.loadAsync(new URL(name + '.glb', import.meta.url).href);
    if (name === 'walker') clips = animations;
    if (name.startsWith('rifle')) riflePoses.set(scene, bindRifle(scene, animations));
    scene.traverse((o) => {
      if (o.name.startsWith('COL_') || /^ART(09|11)_Door/.test(o.name)) o.visible = false;
      if (o.isMesh) {
        o.castShadow = true;
        o.receiveShadow = true;
        prepareMaterial(o.material, name.startsWith('rifle') || name === 'inez');
        if (low) {
          const m = o.material;
          o.material = new T.MeshLambertMaterial({
            name: m.name,
            color: m.color,
            map: m.map,
            side: m.side,
            transparent: m.transparent,
            opacity: m.opacity,
            alphaTest: m.alphaTest,
          });
        }
      }
    });
    art[name] = scene;
    return scene;
  };
  await Promise.all(
    [
      'walker',
      'rifle',
      'FPSArms_V1_OliveField',
      'inez',
      'deni',
      'worker',
      'catalog',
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
  );
  const renderer = new T.WebGLRenderer({ canvas, context: gl });
  renderer.setSize(canvas.width, canvas.height, false);
  renderer.shadowMap.enabled = !low;
  renderer.shadowMap.type = T.PCFShadowMap;
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(64, canvas.width / canvas.height, 0.06, 480);
  const textures = {};
  await Promise.all(
    ['forest_floor', 'asphalt', 'gravel'].map(async (name) => {
      const map = await new T.TextureLoader().loadAsync(new URL(name + '.jpg', import.meta.url).href);
      map.wrapS = map.wrapT = T.RepeatWrapping;
      map.colorSpace = T.SRGBColorSpace;
      map.anisotropy = 4;
      textures[name] = map;
    }),
  );
  const updateCast = districtCast(scene, world);
  const updateDistrict = districtArt(scene, world, load);
  const updateTerrain = terrain(scene, world, textures, low);
  const buildings = [];
  for (const s of world.sites) {
    let model;
    if (s.id === 'I01') model = art.cottage;
    else if (s.id === 'I1') model = art.clinic;
    else if (s.id === 'D4') {
      model = art.relay.getObjectByName('BLDG_D4_Master_relay');
    } else {
      const source =
        art.catalog.getObjectByName(s.model) ??
        art.catalog.children.find((o) => o.name.startsWith('BLDG_' + s.id + '_'));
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
  populateCampaign(T,scene,world);
  const panelMaterial = new T.MeshLambertMaterial({color:0x65412a});
  const panelGeometry = new T.BoxGeometry(1,2.18,0.12);
  const panels = new Map();
  function updateDoors() {
    for (const d of world.doors) {
      if (d.open) {
        panels.get(d)?.removeFromParent();
        continue;
      }
      if (!panels.has(d)) {
        const panel = new T.Mesh(panelGeometry,panelMaterial);
        panel.scale.x=d.width;
        panel.position.set(d.x,d.floor+1.09,-d.z);
        panel.castShadow=true;
        panels.set(d,panel);
      }
      const mesh = panels.get(d);
      if (!mesh.parent) scene.add(mesh);
    }
  }
  function makeTree(t) {
    const model = art[t.type].clone();
    model.position.set(t.x, t.y - (t.type === 'rocks' ? 1.1 : 0.1), -t.z);
    model.scale.setScalar(t.size);
    model.rotation.y = t.angle;
    return model;
  }
  const liveTrees = new Map();
  const cars = [art.hatchback, art.van, art.pickup].map(centerVehicle);
  const roll = cars.map(bindWheels);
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
  const dispatch = booth();
  // The master stages the rig in a lineup, 3.3 metres left of its gameplay origin.
  art.walker.getObjectByName('INF01_Walker_Rig').position.x = 0;
  const weaponScene = new T.Scene();
  const inspection = inspectFitting(load, weaponScene);
  let gun = art.rifle;
  const support = supportArm(art.FPSArms_V1_OliveField);
  weaponScene.add(support);
  let streaming = false;
  function streamWeapon() {
    if (low || streaming) return;
    streaming = true;
    load('rifle-hero')
      .then(() => {
        weaponScene.remove(gun);
        gun = art['rifle-hero'];
        weaponScene.add(gun);
      })
      .catch((error) => console.warn('Keeping rifle proxy', error));
  }
  const weaponCamera = new T.PerspectiveCamera(58, camera.aspect, 0.025, 3);
  const key = new T.DirectionalLight(0xffecd2, 2.1);
  key.position.set(-1, 3, -2);
  const fill = new T.DirectionalLight(0xc7e1ff,1.8);
  fill.position.set(2,1,2);
  weaponScene.add(gun, fill, key, new T.HemisphereLight(0xe7f2ff, 0xb1b1ab, 1.8));
  const actors = [];
  const updateStage = stage(scene, world, art, clips, actors);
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
    if (low) return;
    if (!outside) {
      outside = new T.WebGLCubeRenderTarget(128, {
        generateMipmaps: true,
        minFilter: T.LinearMipmapLinearFilter,
      });
      const capture = new T.CubeCamera(0.12, 150, outside);
      capture.position.copy(camera.position);
      capture.position.y += 12;
      capture.update(renderer, scene);
      weaponScene.environment = outside.texture;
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
  const noBob = new URLSearchParams(globalThis.location?.search ?? '').has('nobob');
  const camCfg = noBob
    ? { bobEnabled: false, bobScale: 0, breathScale: 0, impulseScale: 0 }
    : { bobEnabled: true, bobScale: 1, breathScale: 1, impulseScale: 1 };
  const recoilRig = createRecoilState(0.25, 0.15);
  const handlingRig = createHandlingController(0.22);
  const opticZeroPitch = opticZeroPitchBallisticRad(0.06, 50, 850);
  let adsWeight = 0;
  let lastViewTick;
  let lastMuzzle;
  return (p, height, state, encounter, intro, seconds = 0, combatEffect = null) => {
    if (encounter) streamWeapon();
    const opening = [1,2].includes(state.mission);
    if (opening && encounter && !state.travel.opening.dispatch_seen) return dispatch(renderer, intro);
    updateStage(p, encounter, state.travel.opening);
    const { occupied, parked } = state.travel;
    updateTerrain(p);
    updateDistrict(p, seconds, state);
    updateCast(p, seconds, p.local?.campaign);
    const viewTick = Math.round(seconds * 60);
    const elapsedTicks = lastViewTick === undefined ? 1 : Math.max(0, viewTick - lastViewTick);
    lastViewTick = viewTick;
    p02.update(p, height, state, viewTick);
    for (const model of buildings)
      model.visible = Math.hypot(model.position.x - p.x, -model.position.z - p.z) < (low ? 130 : 360);
    updateDoors();
    for (let i = 0; i < world.trees.length; i++) {
      const t = world.trees[i];
      const dx=t.x-p.x, dz=t.z-p.z;
      const radius = (low ? 65 : 135) + (liveTrees.has(i) ? 8 : 0);
      if (dx*dx+dz*dz < radius*radius) {
        if (!liveTrees.has(i)) {
          const tree=makeTree(t);
          liveTrees.set(i,tree);
          scene.add(tree);
        }
      } else if (liveTrees.has(i)) {
        scene.remove(liveTrees.get(i));
        liveTrees.delete(i);
      }
    }
    cars.forEach((car, i) => {
      const v = parked[i];
      car.visible = Math.hypot(p.x - v.x, p.z - v.z) < (low ? 65 : 240);
      car.position.set(v.x, world.roadHeight(v.x, v.z) + 0.01, -v.z);
      car.rotation.y = Math.PI - v.yaw;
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
    const camOff =
      back === 0
        ? sampleCameraOffsets(viewTick, p.speed ?? 0, p.landingImpulse ?? 0, camCfg)
        : { yM: 0, rollRad: 0, pitchRad: 0 };
    camera.position.set(
      p.x - back * Math.sin(p.yaw),
      height + (back ? 2.4 : camOff.yM),
      -p.z + back * Math.cos(p.yaw),
    );
    camera.rotation.set(back ? -0.32 : p.pitch + camOff.pitchRad, -p.yaw, back ? 0 : camOff.rollRad, 'YXZ');
    const weather = sky.update(seconds, actors);
    key.intensity = 0.9 + 1.2 * weather.day;
    // The unbundled encounter owns the transient WeakMap. Use its event identity
    // so a shot survives skipped render frames without being emitted twice.
    const muzzle = combatEffect?.lastMuzzle;
    const fired = muzzle && muzzle !== lastMuzzle;
    if (muzzle) lastMuzzle = muzzle;
    if (fired) fx.fire(seconds);
    fx.update(weather);
    reflections(weather.day);
    drawWorld(weather);
    const showing = inspection(opening && encounter ? null : p.local?.inspection, viewTick);
    gun.visible = support.visible = !showing;
    if (showing) {
      renderer.autoClear = false;
      renderer.clearDepth();
      renderer.render(weaponScene, weaponCamera);
      renderer.autoClear = true;
    }
    if (encounter && !showing) {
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
      const reload = Math.sin((encounter.reload * Math.PI) / 96);
      gun.position.set(
        blendAds(0.204, 0.0, adsWeight),
        blendAds(-0.21, -0.145, adsWeight) - reload * 0.12 + Math.sin(encounter.ticks * 0.04) * 0.003 * (1 - adsWeight),
        blendAds(-0.33, -0.26, adsWeight) + recoilRig.weaponKickRad * 0.5,
      );
      gun.rotation.set(
        0.095 + opticZeroPitch * adsWeight + recoilRig.weaponKickRad,
        blendAds(0.18, 0.0, adsWeight) + recoilRig.weaponYawRad,
        -reload * 0.7,
      );
      seatArm(support, gun, encounter.reload);
      renderer.autoClear = false;
      renderer.clearDepth();
      renderer.render(weaponScene, weaponCamera);
      renderer.autoClear = true;
    }
  };
}
