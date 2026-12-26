// glTF uses +Y up and -Z north. All simulation positions use metres north.
import { booth } from './booth.js';
import { stage } from './staging.js';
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
  function roadMesh(key) {
    const geometry = new T.BufferGeometry(),
      points = [],
      indices = [],
      uv = [];
    for (const { lane: l, start, end, steps } of roadTiles.get(key)) {
      for (let i = start; i <= end; i++) {
        const k = points.length / 3;
        for (const side of [-3, 3]) {
          const x = l.x + (l.dx * i) / steps + (side * l.dz) / l.len,
            z = l.z + (l.dz * i) / steps - (side * l.dx) / l.len;
          uv.push(x / 6, z / 6);
          points.push(x, ground(x, z) + 0.06, -z);
        }
        if (i > start) indices.push(k - 2, k - 1, k, k, k - 1, k + 1);
      }
    }
    geometry.setAttribute('position', new T.Float32BufferAttribute(points, 3));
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
    const geo = new T.PlaneGeometry(160, 160, 40, 40);
    geo.rotateX(-Math.PI / 2);
    const pos = geo.attributes.position,
      colors = [];
    for (let i = 0; i < pos.count; i++) {
      const east = x + pos.getX(i),
        north = z - pos.getZ(i),
        h = ground(east, north);
      pos.setY(i, h);
      const c =
        0.95 + 0.1 * Math.sin(east * 0.13 + north * 0.19) + 0.04 * Math.cos(east * 2 - north * 1.7);
      geo.attributes.uv.setXY(i, east / 5, north / 5);
      colors.push(1.35 * c, 2.45 * c, 1.25 * c);
    }
    geo.setAttribute('color', new T.Float32BufferAttribute(colors, 3));
    geo.computeVertexNormals();
    const mesh = new T.Mesh(geo, grass);
    mesh.position.set(x, 0, -z);
    mesh.receiveShadow = true;
    scene.add(mesh);
    return mesh;
  }
  let last;
  return (p) => {
    const a = Math.floor(p.x / 160),
      b = Math.floor(p.z / 160);
    if (last === a + b * 100) return;
    last = a + b * 100;
    const live = new Set();
    const span = low ? 1 : 2;
    for (let i = a - span; i <= a + span; i++)
      for (let j = b - span; j <= b + span; j++) {
        const key = i + 100 * j;
        live.add(key);
        if (roadTiles.has(key) && !liveRoads.has(key)) {
          const mesh = roadMesh(key);
          scene.add(mesh);
          liveRoads.set(key, mesh);
        }
        if (!tiles.has(key)) tiles.set(key, tile(i * 160 + 80, j * 160 + 80));
      }
    for (const [key, m] of tiles)
      if (!live.has(key)) {
        scene.remove(m);
        m.geometry.dispose();
        tiles.delete(key);
        const strip = liveRoads.get(key);
        if (strip) {
          scene.remove(strip);
          strip.geometry.dispose();
          liveRoads.delete(key);
        }
      }
  };
}

export async function renderer(canvas, world) {
  const gl = canvas.getContext('webgl2', { antialias: false });
  if (!gl) throw Error('WebGL 2 unavailable');
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const low = info && /swiftshader|llvmpipe/i.test(gl.getParameter(info.UNMASKED_RENDERER_WEBGL));
  if (low) {
    canvas.width = 720;
    canvas.height = 360;
    gl.viewport(0, 0, canvas.width, canvas.height);
  }
  const loader = new GLTFLoader(),
    art = {};
  let clips;
  const load = async (name) => {
    const { scene, animations } = await loader.loadAsync(new URL(name + '.glb', import.meta.url).href);
    if (name === 'walker') clips = animations;
    scene.traverse((o) => {
      if (o.name.startsWith('COL_') || /^ART(09|11)_Door/.test(o.name)) o.visible = false;
      if (o.isMesh) {
        o.castShadow = true;
        o.receiveShadow = true;
        if (low) {
          const m = o.material;
          o.material = new T.MeshLambertMaterial({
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
  };
  await Promise.all(
    [
      'walker',
      'rifle',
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
  const horizon = document.createElement('canvas');
  horizon.width = 4;
  horizon.height = 512;
  const ctx = horizon.getContext('2d'),
    sky = ctx.createLinearGradient(0, 0, 0, 512);
  sky.addColorStop(0, '#426278');
  sky.addColorStop(0.31, '#94abb1');
  sky.addColorStop(0.5, '#ebd9bb');
  sky.addColorStop(1, '#aabcb5');
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, 4, 512);
  scene.background = new T.CanvasTexture(horizon);
  scene.background.colorSpace = T.SRGBColorSpace;
  scene.fog = new T.FogExp2(0xcbd4cf, 0.011);
  const sun = new T.DirectionalLight(0xffe6bf, 2.3);
  sun.castShadow = true;
  Object.assign(sun.shadow.camera, { left: -33, right: 33, bottom: -33, top: 33, near: 1, far: 145 });
  sun.shadow.mapSize.set(1024, 1024);
  sun.shadow.normalBias = 0.032;
  scene.add(sun, sun.target, new T.HemisphereLight(0xe7f2ff, 0xc6b490, 1.75));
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
    buildings.push(model);
  }
  const groves = world.trees.map((t) => {
    const model = art[t.type].clone();
    model.position.set(t.x, t.y - (t.type === 'rocks' ? 1.1 : 0.1), -t.z);
    model.scale.setScalar(t.size);
    model.rotation.y = t.angle;
    return model;
  });
  const liveTrees = new Set();
  const cars = [art.hatchback, art.van, art.pickup];
  const wheels = [];
  for (const car of cars) {
    scene.add(car);
    car.traverse((o) => {
      if (o.isBone && o.name.startsWith('Wheel_')) wheels.push([o, o.quaternion.clone()]);
    });
  }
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
  const gun = art.rifle;
  const weaponCamera = new T.PerspectiveCamera(58, camera.aspect, 0.025, 3);
  const key = new T.DirectionalLight(0xffecd2, 2.1);
  key.position.set(-1, 3, -2);
  weaponScene.add(gun, key, new T.HemisphereLight(0xe7f2ff, 0xb1b1ab, 1.8));
  const updateStage = stage(scene, world, art, clips);
  return (p, height, state, encounter, intro) => {
    if (encounter && !state.travel.opening.dispatch_seen) return dispatch(renderer, intro);
    updateStage(p, encounter, state.travel.opening);
    const { occupied, parked } = state.travel;
    updateTerrain(p);
    for (const model of buildings)
      model.visible = Math.hypot(model.position.x - p.x, -model.position.z - p.z) < (low ? 130 : 360);
    for (let i = 0; i < groves.length; i++) {
      const t = world.trees[i],
        mesh = groves[i];
      const visible = Math.hypot(t.x - p.x, t.z - p.z) < (low ? 45 : 135);
      if (visible && !liveTrees.has(i)) {
        scene.add(mesh);
        liveTrees.add(i);
      }
      if (!visible && liveTrees.delete(i)) scene.remove(mesh);
    }
    cars.forEach((car, i) => {
      const v = parked[i];
      car.visible = Math.hypot(p.x - v.x, p.z - v.z) < (low ? 65 : 240);
      car.position.set(v.x, world.ground(v.x, v.z) + (world.onRoad(v.x, v.z) ? 0.065 : 0.01), -v.z);
      car.rotation.y = Math.PI - v.yaw;
    });
    for (const [bone, rest] of wheels) {
      bone.quaternion.copy(rest);
      bone.rotateY((state.vehicles[0].km * 1000) / 0.315);
    }
    pieces.forEach(
      (m, i) =>
        (m.visible = !(encounter && i === 0) && !state.fragments.includes(world.fragments[i].index)),
    );
    const back = occupied === null ? 0 : 6.8;
    camera.position.set(
      p.x - back * Math.sin(p.yaw),
      height + (back ? 2.4 : 0),
      -p.z + back * Math.cos(p.yaw),
    );
    camera.rotation.set(back ? -0.32 : p.pitch, -p.yaw, 0, 'YXZ');
    sun.target.position.set(p.x, height, -p.z);
    sun.position.copy(sun.target.position).add(new T.Vector3(-36, 57, 26));
    renderer.render(scene, camera);
    if (encounter && state.travel.opening.step > 0) {
      const recoil = encounter.shot / 6;
      const reload = Math.sin((encounter.reload * Math.PI) / 96);
      gun.position.set(
        0.204,
        -0.21 - reload * 0.12 + Math.sin(encounter.ticks * 0.04) * 0.003,
        -0.33 + recoil * 0.05,
      );
      gun.rotation.set(0.095 + recoil * 0.095, 0.18, -reload * 0.7);
      renderer.autoClear = false;
      renderer.clearDepth();
      renderer.render(weaponScene, weaponCamera);
      renderer.autoClear = true;
    }
  };
}
