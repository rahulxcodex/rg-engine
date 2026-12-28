import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { arena, specs, spawn, impact, hear, sees, waypoint } from '../infected-p05.js';
import { animate, dress } from '../body-p05.js';
const renderer = new T.WebGLRenderer({ antialias: true });
document.body.append(renderer.domElement);
const scene = new T.Scene(),
  camera = new T.PerspectiveCamera(48, 1, 0.1, 100);
scene.background = new T.Color(0x28372e);
camera.position.set(0, 13, 15);
camera.lookAt(0, 0, 0);
function resize() {
  const width = Math.max(1,innerWidth-document.querySelector('aside').offsetWidth);
  renderer.setSize(width, innerHeight);
  camera.aspect = width / innerHeight;
  const scale = Math.max(1, .95/camera.aspect);
  camera.position.set(0,13*scale,15*scale);
  camera.updateProjectionMatrix();
}
window.onresize = resize;
resize();
scene.add(new T.HemisphereLight(0xfff8e6, 0xabcaba, 2));
const sun = new T.DirectionalLight(0xffe4ba, 2);
sun.position.set(5, 10, 7);
scene.add(sun);
scene.add(new T.GridHelper(24, 24, 0xb9ae83, 0x506358));
function block(x, y, z, color) {
  const m = new T.Mesh(new T.BoxGeometry(x, y, z), new T.MeshStandardMaterial({ color }));
  scene.add(m);
  m.position.y = y / 2;
  return m;
}
const marker = block(0.5, 1.5, 0.5, 0xf8eb9b),
  panel = block(4, 2, 0.3, 0x944e39);
const select = document.querySelector('select'),
  log = document.querySelector('pre');
const kinds = Object.keys(specs);
for (const k of [...kinds, 'Mixed']) select.add(new Option(k, k));
const loader = new GLTFLoader(),
  keys = new Set();
let loading = true;
let cast = [],
  p,
  door,
  tick,
  epoch = 0;
const solid = (x, z) => door.closed && Math.abs(x) < 2 && Math.abs(z) < 0.16;
async function start() {
  const version = ++epoch;
  loading = true;
  for (const c of cast) {
    scene.remove(c.m, c.line);
    c.m.traverse((o) => {
      if (o.isMesh) {
        o.geometry.dispose();
        o.material.dispose();
      }
    });
    c.line.geometry.dispose();
    c.line.material.dispose();
  }
  cast = [];
  tick = 0;
  door = { x: 0, z: 0, closed: select.value === 'Breaker', weak: true };
  p = { x: 0, z: 2, hp: 100 };
  log.textContent = 'Loading rigs…';
  const selected = select.value === 'Mixed' ? kinds : [select.value];
  for (const [j, k] of selected.entries()) {
    const i = kinds.indexOf(k);
    const { scene: m, animations } = await loader.loadAsync(
      '../pkg/p5_inf' +
        String(i + 1).padStart(2, '0') +
        '_' +
        k.toLowerCase() +
        '.glb',
    );
    if (version !== epoch) return;
    dress(m, i);
    const w = spawn(k, i, selected.length === 1 ? 0 : ((j % 5) - 2) * 2, -1 - Math.floor(j / 5) * 3, 26);
    const line = new T.Line(new T.BufferGeometry(), new T.LineBasicMaterial({ color: 0xe2aa62 }));
    scene.add(m, line);
    cast.push({ w, m, line, animations, mixer: new T.AnimationMixer(m) });
  }
  loading = false;
}
select.onchange = document.querySelector('#reset').onclick = start;
window.onkeyup = (e) => keys.delete(e.code);
window.onkeydown = (e) => {
  keys.add(e.code);
  if (e.repeat) return;
  if (e.code === 'KeyC') door.closed = !door.closed;
  if (e.code === 'KeyE')
    hear(
      cast.map((c) => c.w),
      { x: 6, z: -3 },
      25,
      solid,
    );
  for (const { w } of cast)
    if (Math.hypot(p.x - w.x, p.z - w.z) < 2.5) {
      if (e.code === 'KeyX') w.disabled = w.broken = true;
      if (e.code === 'Space') {
        impact(w, p, 10);
        w.stun = 50;
      }
    }
};
function step() {
  tick++;
  const dx = Number(keys.has('KeyD')) - Number(keys.has('KeyA')),
    dz = Number(keys.has('KeyS')) - Number(keys.has('KeyW'));
  const speed = cast.some((c) => c.w.pulling) ? 0.02 : 0.06;
  if (!solid(p.x + dx * speed, p.z + dz * speed)) {
    p.x += dx * speed;
    p.z += dz * speed;
  }
  Object.assign(p, {
    moving: !!(dx || dz),
    quiet: keys.has('KeyQ'),
    reflective: keys.has('KeyF'),
    brace: keys.has('KeyB'),
    deep: p.x < 3,
  });
  const actors = cast.map((c) => c.w);
  if (p.moving && !p.quiet && tick % 30 === 0) hear(actors, p, 7, solid);
  p.hp -= arena(actors, p, {
    door,
    solid,
    shade: { x: -7, z: -3 },
    route: (w, q) => waypoint(w, q, solid, tick, w.id),
  });
}
let last = performance.now(),
  credit = 0;
renderer.setAnimationLoop((now) => {
  if (loading) return;
  const dt = Math.max(0, Math.min(0.1, (now - last) / 1000));
  last = now;
  credit += dt * 60;
  while (credit >= 1) {
    step();
    credit--;
  }
  panel.visible = door.closed;
  marker.position.set(p.x, 0.75, p.z);
  const lines = ['Tick ' + tick + ' · HP ' + p.hp];
  for (const c of cast) {
    const { w, m, line } = c;
    m.position.set(w.x, w.kind === 'Clinger' && !w.grounded ? 2 : 0, w.z);
    m.rotation.y = w.yaw;
    const pose = w.pose;
    if (pose !== c.pose) {
      c.action?.fadeOut(0.12);
      c.action = c.mixer.clipAction(c.animations.find((a) => a.name.endsWith('_' + pose)));
      c.action.reset().fadeIn(0.12).play();
      c.pose = pose;
    }
    animate(c, w, dt);
    line.visible = !!w.memory;
    if (line.visible)
      line.geometry.setFromPoints([
        new T.Vector3(w.x, 0.1, w.z),
        new T.Vector3(w.goal.x, 0.1, w.goal.z),
      ]);
    lines.push(
      [
        w.kind,
        sees(w, p, solid) ? 'sight' : w.memory ? 'memory' : 'idle',
        w.tell ?? w.pose,
        w.windup,
        w.last ?? '',
        w.stun,
      ].join(' '),
    );
  }
  if (cast.length) log.textContent = lines.join('\n');
  renderer.render(scene, camera);
});
start();
