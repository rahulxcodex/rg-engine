import { stageBoss } from './rail-port-stage.js';
import {specs} from './infected-p05.js';
import { fitCast, fitAdult } from './cast-p06.js';
import { castPositions } from './people-p06.js';
import { dress, animate } from './body-p05.js';
import * as T from 'three';
import { clone } from 'three/addons/utils/SkeletonUtils.js';
import { ladder, distance } from './encounter.js';
import openingStops from './opening.json';
import openingJobs from './phase1-jobs.json';
import rail from './data/phase2/route.json';
import railJobs from './data/phase2/jobs.json';
import port from './data/phase3/route.json';
import portJobs from './data/phase3/jobs.json';
export const stops = [...openingStops,...rail,...port];
export const jobs = [...openingJobs,...railJobs,...portJobs];
import { targetFor } from './phase1-field.js';

// Gestures are sampled from simulation time so seeking and pauses preserve the pose.
export function openingPose(index, tick, step, moving, cue) {
  const cycle = Math.sin(tick * 0.085);
  if (index === 2) {
    // Alternate the ladder grips while keeping the upper arms raised.
    return { elbow: 0.34 + cycle * 0.19, left: 0.34 - cycle * 0.19, nod: -0.18 };
  }
  if (index === 1) {
    const listen = cue?.id === 'hatch' ? Math.sin(Math.PI * Math.min(1, cue.cursor / 90)) : 0;
    return { elbow: 0.16 + 0.9 * listen, left: 0.08, nod: 0.21 * listen };
  }
  // Inez keeps the case low. Offset the free elbow during the walk.
  return { elbow: step >= 6 ? 0.05 : 0.18, left: moving ? 0.25 + cycle * 0.12 : 0.09, nod: 0.06 };
}

export function stage(scene, world, art, clips, actors = [], stream) {
  const drawBoss = stageBoss(scene,stream,world.ground);
  const gate = new T.Group();
  scene.add(gate);
  gate.position.set(1688, world.ground(1688, 1385), -1385);
  for (let j = 0; j <= 12; j++) box(gate, j / 3, 0.75, 0, 0.065, 1.5, 0.065, 0x305749);
  for (const h of [0.24, 1.23]) box(gate, 2, h, 0, 4, 0.08, 0.07, 0x305749);
  box(gate, 3.8, 0.95, 0, 0.25, 0.15, 0.12, 0xd5983e);
  const set = new T.Group();
  scene.add(set);
  const at = (model, q, h = 0) => {
    const floor = Math.abs(q.x - 959) < 8 && Math.abs(q.z - 959) < 6.25 ? 0.24 : 0;
    model.position.set(q.x, world.ground(q.x, q.z) + floor + h, -q.z);
  };
  function box(parent, x, y, z, w, h, d, color) {
    const mesh = new T.Mesh(
      new T.BoxGeometry(w, h, d),
      new T.MeshStandardMaterial({ color, roughness: 0.68 }),
    );
    mesh.position.set(x, y, z);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    parent.add(mesh);
    return mesh;
  }
  const iron = 0x243239,
    brass = 0xe4a843,
    cream = 0xe4ddbf,
    red = 0xad3927;
  const fixtures = [];
  function group(q) {
    const g = new T.Group();
    at(g, q);
    set.add(g);
    fixtures.push([q, g]);
    return g;
  }
  // Repeat a small set of roadside meshes in batches to keep the verge inexpensive.
  function batch(geometry, color, transforms) {
    const mesh = new T.InstancedMesh(geometry, new T.MeshStandardMaterial({ color }), transforms.length);
    const dummy = new T.Object3D();
    transforms.forEach(([x, z, h, w, y, d, angle = 0], i) => {
      dummy.position.set(x, world.ground(x, z) + h, -z);
      dummy.rotation.y = angle;
      dummy.scale.set(w, y, d);
      dummy.updateMatrix();
      mesh.setMatrixAt(i, dummy.matrix);
    });
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    set.add(mesh);
  }
  const cube = new T.BoxGeometry(),
    paint = [],
    posts = [],
    trunks = [],
    needles = [],
    rails = [];
  for (let z = 940; z < 1034; z += 4) {
    paint.push([943, z, 0.089, 0.105, 0.01, 2.1]);
    for (const x of [940.35, 945.65]) paint.push([x, z, 0.088, 0.085, 0.01, 3.99]);
    if ((z > 952 && z < 969) || (z > 977 && z < 1000)) {
      posts.push([949, z, 0.54, 0.15, 1.1, 0.15]);
      rails.push([949, z + 2, 0.86, 0.13, 0.23, 4]);
    }
  }
  for (let i = 0; i < 160; i++) {
    const x = 900 + ((i * 41) % 105),
      z = 1009 + ((i * 79) % 45);
    if (x > 983 || world.onRoad(x, z, 4.6) || Math.hypot(x - 1000, z - 1000) < 12) continue;
    const height = 4 + ((i * 13) % 9);
    trunks.push([x, z, height * 0.28, 0.32, height * 0.56, 0.32]);
    for (let j = 0; j < 3; j++)
      needles.push([x, z, height * (0.51 + j * 0.2), 2.6 - j * 0.47, height * 0.56, 2.6 - j * 0.47, i]);
  }
  batch(cube, 0xd6c69c, paint);
  batch(cube, 0x465758, posts);
  batch(cube, 0xa8b0a6, rails);
  batch(cube, 0x57483d, trunks);
  batch(new T.ConeGeometry(1, 1, 8), 0x26443b, needles);
  for (const z of [957, 981, 1005]) {
    const g = group({ x: 937, z });
    box(g, 0, 3.6, 0, 0.2, 7.2, 0.2, 0x5e4b37);
    for (const h of [6.2, 6.8]) box(g, 0, h, 0, 2.6, 0.12, 0.16, iron);
    for (const x of [-1, 1]) {
      const path = new T.QuadraticBezierCurve3(
        new T.Vector3(x, 6.9, 0),
        new T.Vector3(x, 5, -12),
        new T.Vector3(x, 6.9, -24),
      );
      g.add(
        new T.Mesh(
          new T.TubeGeometry(path, 20, 0.025, 4, false),
          new T.MeshStandardMaterial({ color: iron }),
        ),
      );
    }
  }
  const sign = group({ x: 947, z: 975 });
  for (const x of [-0.95, 0.95]) box(sign, x, 1.34, 0, 0.095, 2.68, 0.09, iron);
  const canvas = document.createElement('canvas');
  canvas.width = 512;
  canvas.height = 192;
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#19534b';
  ctx.fillRect(0, 0, 512, 192);
  ctx.strokeStyle = ctx.fillStyle = '#f9edc6';
  ctx.lineWidth = 6;
  ctx.strokeRect(8, 8, 496, 176);
  ctx.font = 'bold 66px sans-serif';
  ctx.fillText('✚  CLINIC  →', 42, 90);
  ctx.font = 'bold 36px sans-serif';
  ctx.fillText('WEST ROAD   /   07', 49, 149);
  const face = new T.CanvasTexture(canvas);
  face.colorSpace = T.SRGBColorSpace;
  const panel = box(sign, 0, 2.3, 0, 2.8, 1.05, 0.08, cream);
  panel.material.map = face;
  const cable = [];
  const circuit = openingStops.filter((q) => /board|window|west|garden|east|loop/.test(q.id));
  for (let i = 1; i < circuit.length; i++) {
    const a = circuit[i - 1],
      b = circuit[i],
      n = Math.ceil(distance(a, b));
    for (let j = 0; j < n; j++) {
      const x = a.x + ((b.x - a.x) * j) / n,
        z = a.z + ((b.z - a.z) * j) / n;
      cable.push(new T.Vector3(x, world.ground(x, z) + 0.14, -z));
    }
  }
  const wire = new T.Mesh(
    new T.TubeGeometry(new T.CatmullRomCurve3(cable), cable.length, 0.052, 6, false),
    new T.MeshStandardMaterial({ color: brass }),
  );
  set.add(wire);
  const car = art.hatchback.clone();
  at(car, { x: 976, z: 977 });
  set.add(car);
  const windows = [];
  const lamps = [];
  let caseProp, caseHeight, chip, tray;
  const remote = group({ x: 958, z: 958 });
  box(remote, 0, 0.48, 0, 0.08, 0.96, 0.08, iron);
  tray = box(remote, 0, 0.98, 0, 0.67, 0.04, 0.42, 0xb8c7c8);
  for (const sign of [-1, 1])
    box(tray, 0, 0.04, sign * 0.2, 0.67, 0.07, 0.018, 0x94a5ae);
  const cup = group(stops.find(q => q.id === 'shutter'));
  function cylinder(parent, x, y, z, radius, height, color) {
    const mesh = new T.Mesh(new T.CylinderGeometry(radius,radius,height,20),
      new T.MeshStandardMaterial({color,roughness:0.42}));
    mesh.position.set(x,y,z);
    parent.add(mesh);
    return mesh;
  }
  cylinder(cup,0,0.08,0,0.075,0.16,cream);
  cylinder(cup,0,0.16,0,0.079,0.012,0x226989);
  box(cup,0.09,0.085,0,0.055,0.07,0.018,cream);
  const trolley = group(stops.find(q => q.id === 'cart'));
  box(trolley,0,0.28,0,1.35,0.11,0.72,iron);
  for (const x of [-0.49,0.49]) for (const z of [-0.3,0.3])
    cylinder(trolley,x,0.13,z,0.13,0.09,iron).rotation.x = Math.PI/2;
  for (const z of [-0.32,0.32]) box(trolley,-0.6,0.69,z,0.05,0.79,0.05,brass);
  box(trolley,-0.6,1.08,0,0.05,0.05,0.69,brass);
  const coachStart = rail.find(q=>q.id==='coach');
  const coach = group(coachStart);
  box(coach,0,1.3,-2.1,8.4,1.9,2.3,0x214642);
  box(coach,0,2.33,-2.1,8.6,.16,2.5,0x647579);
  for (const x of [-3,-2,-1,0,1,2,3]) {
    box(coach,x,1.63,-.94,.8,.72,.05,0x91a7ae);
    box(coach,x,.97,-.94,1,.08,.07,brass);
  }
  for (const x of [-3.2,-2.4,2.4,3.2])
    cylinder(coach,x,.35,-1.15,.35,.15,iron).rotation.x=Math.PI/2;
  const courier = clone(art.worker);
  set.add(courier);
  const residents = [0,1].map(() => {
    const actor = clone(art.worker);
    set.add(actor);
    return actor;
  });
  const paddles = [];
  const cold = [];
  for (const q of [...stops, ...jobs.flatMap(j => j.tasks)]) {
    if (['cart','bridge','power'].includes(q.id)) continue;
    if (q.other) {
      const exit = group(q.other);
      box(exit,0,1,0,0.1,2,0.1,iron);
      box(exit,0,1.72,0,0.8,0.32,0.03,0x19695a);
      box(exit,0,1.72,0,0.48,0.055,0.04,cream);
    }
    if (['slide', 'badge', 'pad'].includes(q.id)) continue;
    const g = group(q);
    if (q.via) {
      const exit = group(q.via);
      box(exit,0,0.8,0,0.09,1.6,0.09,iron);
      box(exit,0,1.45,0,0.72,0.34,0.06,brass);
    }
    if (['gutter','pipe','elbow','taps','chute'].includes(q.id)) {
      cylinder(g,0,0.85,0,0.105,1.7,iron);
      for(const h of [0.3,1.1,1.4]) cylinder(g,0,h,0,0.123,0.06,brass);
      box(g,0.44,1.62,0,0.95,0.17,0.17,iron);
      continue;
    }
    if (q.id==='token') {
      box(g,0,0.46,0,0.66,0.92,0.48,iron);
      const half = new T.Mesh(new T.CylinderGeometry(.15,.15,.025,32,1,false,.1,3.38),new T.MeshStandardMaterial({color:brass}));
      half.rotation.x=1.57;
      half.position.set(0,1.05,0);
      g.add(half);
      continue;
    }
    if (q.id==='stripe' || q.id==='impact') {
      for(let j=-4;j<=4;j++) box(g,j*.28,.055,0,.28,.1,1.45,j%2?brass:iron);
      continue;
    }
    if (q.id==='net') {
      for(let i=-1;i<=1;i++) {
        box(g,i*8,.07,-.45,7.8,.14,1.4,0x876745);
        for(const dx of [-3.7,3.7]) {
          for(const side of [-.26,.26]) box(g,i*8+dx+side,-.4,-1.16,.065,1.6,.065,cream);
          for(let n=0;n<5;n++) box(g,i*8+dx,-n*.22,-1.16,.55,.05,.055,cream);
        }
      }
      const ring=new T.Mesh(new T.TorusGeometry(.39,.085,10,28),new T.MeshStandardMaterial({color:cream}));
      ring.position.set(1,1,-1);
      g.add(ring);
      continue;
    }
    if (['points','lever','brake1','brake2','dial','port','starboard','span'].includes(q.id) || q.id === 'paddles' || q.id === 'transformer' || q.id === 'hinge' || q.id === 'fuse') {
      box(g,0,0.78,0,1.18,1.56,0.48,iron);
      for (const x of [-0.27,0.27]) {
        box(g,x,1.1,0.25,0.36,0.55,0.06,cream);
        const lever = box(g,x,1.1,0.38,0.11,0.36,0.13,x < 0 ? red : 0x268abd);
        lever.rotation.x = -0.7;
        if (q.id === 'paddles') paddles.push(lever);
      }
      continue;
    }
    if (q.id === 'freezer' || /^S03-[123]$/.test(q.id)) {
      box(g,0,0.68,0,1.65,1.36,0.76,0x68878c);
      for (let n=0;n<9;n++) box(g,0,0.14+n*0.13,0.4,1.53,0.11,0.04,0xbacac6);
      cold.push(box(g,0,1.29,0.44,0.48,0.05,0.06,0x42bdda));
      continue;
    }
    if (/^tin|^S0|ledger|meal|book/.test(q.id)) {
      box(g,0,0.43,0,0.78,0.86,0.58,0x745139);
      if (/^tin|^S01/.test(q.id)) {
        cylinder(g,0,1.01,0,0.14,0.3,cream);
        cylinder(g,0,1.17,0,0.148,0.04,q.id.startsWith('S') ? 0x2361b3 : brass);
      } else {
        box(g,0,0.89,0,0.45,0.05,0.32,cream);
        for (let j=0;j<4;j++) box(g,0,0.92,j*0.05-0.09,0.32,0.01,0.012,0x264865);
      }
      continue;
    }
    if (q.pharmacy) {
      const release = group(q.pharmacy);
      box(release, 0, 0.74, 0, 0.08, 1.48, 0.08, iron);
      box(release, 0, 1.36, 0, 0.34, 0.44, 0.15, cream);
      box(release, 0, 1.36, 0.11, 0.18, 0.2, 0.1, red);
    }
    if (q.id.startsWith('window')) {
      box(g, 0, 1.23, 2.62, 4, 2.46, 2.5, 0xa39c7b);
      box(g, 0, 2.53, 2.56, 4.4, 0.18, 3, 0x384d4c);
      for (const x of [-3.2, 3.2]) {
        box(g, x, 0.46, 1, 1.6, 0.07, 0.14, cream);
        for (let j = -3; j <= 3; j++) box(g, x + j * 0.24, 0.45, 1, 0.16, 0.94, 0.1, 0xb7ae8e);
      }
      box(g, 0, 0.47, 1.3, 4, 0.94, 0.2, 0x765941);
      for (const x of [-1.9, 0, 1.9]) box(g, x, 1.5, 1.3, 0.1, 1.2, 0.12, cream);
      for (let i = 0; i < 8; i++) box(g, 0, 1 + i * 0.15, 1.3, 4, 0.09, 0.1, 0x5b7367).rotation.x = 0.42;
      windows.push(box(g, 0, 0.54, 0.3, 3, 0.055, 0.055, brass));
      continue;
    }
    if (['west', 'east', 'garden'].includes(q.id)) {
      box(g, 0, 1.4, 0, 0.11, 2.8, 0.11, iron);
      const cone = new T.Mesh(
        new T.CylinderGeometry(0.36, 0.095, 0.54, 24, 1, true),
        new T.MeshStandardMaterial({ color: cream, side: T.DoubleSide }),
      );
      cone.rotation.x = Math.PI / 2;
      cone.position.y = 2.6;
      g.add(cone);
      box(g, 0, 1.3, 0.12, 0.33, 0.23, 0.09, brass);
      continue;
    }
    if (q.id === 'board') {
      box(g, 0, 1.4, 0, 1.6, 0.92, 0.12, 0x17453d);
      for (const x of [-0.69, 0.69]) box(g, x, 0.48, 0, 0.09, 1, 0.09, iron);
      for (let i = 0; i < 6; i++)
        box(g, -0.35 + i * 0.14, 1.62 - i * 0.08, 0.07, 0.23, 0.02, 0.02, cream).rotation.z = -0.45;
      continue;
    }
    if (q.id === 'shutter' || q.id === 'hatch') {
      for (let j = 0; j < 10; j++) box(g, 0, 0.62 + j * 0.105, 0, 1.14, 0.1, 0.12, 0x617472);
      box(g, 0, 0.53, 0, 0.44, 0.08, 0.18, brass);
      continue;
    }
    if (q.id === 'car' || q.id === 'horn') continue;
    if (q.id === 'pack' || q.id === 'case') {
      const pack = q.id === 'pack';
      if (!pack) {
        box(g, 0, 0.4, 0, 0.12, 0.8, 0.12, iron);
        box(g, 0, 0.8, 0, 0.8, 0.06, 0.52, 0x665041);
      }
      const prop = art[pack ? 'pack-v1' : 'medkit-v1'];
      const bounds = new T.Box3().setFromObject(prop);
      const size = bounds.getSize(new T.Vector3());
      const scale = (pack ? 0.72 : 0.46) / Math.max(size.x, size.y, size.z);
      prop.scale.multiplyScalar(scale);
      const center = bounds.getCenter(new T.Vector3());
      prop.position.set(-center.x * scale, (pack ? 0 : 0.83) - bounds.min.y * scale, -center.z * scale);
      if (!pack) {
        caseProp = prop;
        caseHeight = prop.position.y;
      }
      g.add(prop);
      continue;
    }
    if (q.id === 'band') {
      const copy = group(q.copy);
      box(copy, 0.3, 1.31, 0, 0.22, 0.3, 0.02, cream);
      box(copy, 0.3, 1.28, 0.012, 0.18, 0.04, 0.01, red).rotation.z = 0.25;
      chip = box(g, 0.22, 0.93, 0, 0.048, 0.035, 0.068, 0x111818);
      box(g, 0, 0.8, 0, 0.75, 0.12, 0.42, cream);
      for (const x of [-0.22, 0.22]) box(g, x, 0.89, 0, 0.09, 0.04, 0.27, brass);
      continue;
    }
    box(g, 0, 0.4, 0, 0.12, 0.8, 0.12, iron);
    box(g, 0, 0.8, 0, 0.8, 0.06, 0.52, 0x665041);
    box(g, 0, 0.96, 0, 0.45, 0.26, 0.27, iron);
    box(g, 0, 1.12, 0, 0.34, 0.06, 0.1, brass);
    if (q.id === 'phone')
      for (let i = -1; i <= 1; i++)
        lamps.push(box(g, i * 0.11, 0.97, 0.15, 0.05, 0.05, 0.05, cream));
  }
  // The ladder leans against a low service annex, with a rescue hatch on the roof.
  const annex = group({ x: 1680, z: 1398 });
  box(annex, 0, 1.45, 0, 5, 2.9, 4, 0xbbaf90);
  box(annex, 0, 2.95, 0, 5.45, 0.15, 4.4, iron);
  box(annex, 1.5, 3.08, 0.6, 1.2, 0.1, 1.2, brass);
  for (const x of [-1.6, 0, 1.6]) {
    box(annex, x, 1.65, 2.02, 1.17, 1.15, 0.08, iron);
    for (const sign of [-1, 1]) box(annex, x + sign * 0.275, 1.65, 2.08, 0.47, 1.01, 0.03, 0x54707a);
  }
  const ladderRail = group(ladder);
  for (const x of [-0.32, 0.32]) box(ladderRail, x, 2, 0, 0.07, 4, 0.07, iron);
  for (let i = 1; i <= 12; i++) box(ladderRail, 0, i * 0.3, 0, 0.65, 0.05, 0.07, brass);
  const marker = new T.Mesh(
    new T.OctahedronGeometry(0.14),
    new T.MeshBasicMaterial({ color: 0xffcf64 }),
  );
  set.add(marker);
  const people = ['inez', 'deni', 'worker'].map((k) => {
    const m = art[k];
    actors.push(m);
    set.add(m);
    return m;
  });
  const joints = people.map((m) => {
    const bones = {};
    m.traverse((b) => {
      if (b.isBone) bones[b.name] = { bone: b, rest: b.quaternion.clone() };
    });
    return bones;
  });
  const faces = people.map(fitCast);
  fitAdult(people[0], 0, false); // Inez
  fitAdult(people[1], 1, false); // Deni
  fitAdult(people[2], 2, true); // ladder worker
  const crowd = [];
  const kinds=Object.keys(specs);
  const requested=new Map();
  function unload(c) {
    c.mixer.stopAllAction();
    c.mixer.uncacheRoot(c.m);
    c.m.removeFromParent();
    actors.splice(actors.indexOf(c.m),1);
    c.m.traverse(o=>{
      if(o.isSkinnedMesh) o.skeleton.dispose();
      if(o.isMesh && /Garment|Body/.test(o.name)) o.material.dispose();
    });
  }
  const smoke = new T.Mesh(
    new T.SphereGeometry(4, 20, 12),
    new T.MeshBasicMaterial({
      color: 0xb5c4bb,
      transparent: true,
      side: T.DoubleSide,
      depthWrite: false,
    }),
  );
  set.add(smoke);
  at(smoke, stops[4]);
  let last = 0;
  return (p, s, opening) => {
    gate.visible = distance(p, { x: 1688, z: 1385 }) < 100;
    gate.rotation.y = opening.step >= 20 ? -Math.PI / 2 : 0;
    set.visible = !!s || opening.step >= 20;
    if (!s && set.visible) s = opening.encounter;
    if (!s) return;
    const dt = Math.max(0, s.ticks - last) / 60;
    last = s.ticks;
    const i = opening.step;
    const target = s.caseLost && (i === 3 || i === 4) ? stops[2] : targetFor(stops, jobs, opening, s);
    cup.position.z = -stops[3].z + (i >= 3 ? 0.36 : -0.18);
    residents.forEach((actor,n) => {
      const person = s.residents?.[n];
      actor.visible = !!person && distance(p,person) < 65;
      if (!actor.visible) return;
      at(actor,person,person.moving ? 0.028*Math.abs(Math.sin(s.ticks*0.19)) : 0);
      actor.rotation.y = person.heading ?? 0;
    });
    coach.position.x=s.coachX ?? coachStart.x;
    coach.position.y=world.ground(coach.position.x,coachStart.z);
    courier.visible=target?.id==='courier' && !!s.courier && distance(p,s.courier)<70;
    if (courier.visible) {
      at(courier,s.courier,.025*Math.abs(Math.sin(s.ticks*.14)));
      courier.rotation.y=Math.PI/2;
    }
    trolley.position.x = i > 21 ? stops[21].x : s.cartX ?? stops[20].x;
    trolley.position.y = world.ground(trolley.position.x, stops[20].z);
    const market = opening.choices.includes('power');
    paddles.forEach((lever,n) => {
      const live = i > 38 && n === Number(market);
      lever.rotation.x = live ? 0.7 : -0.7;
      lever.material.emissive.setHex(live ? 0x60cc64 : 0);
    });
    cold.forEach(lamp => lamp.material.emissive.setHex(i > 38 && market ? 0x31bbda : 0));
    caseProp.visible = i <= 2 || !!s.caseLost;
    caseProp.position.y = caseHeight - (s.caseLost ? 0.8 : 0);
    const elapsed = i < 7 ? 0 : Math.max(0, s.ticks - (s.bandTick ?? -60));
    chip.visible = elapsed < 18;
    chip.position.y = 0.93 + Math.min(1, elapsed / 18) ** 2 * 0.64;
    tray.rotation.z = -0.38 * Math.min(1, Math.max(0, elapsed - 16) / 5);
    lamps.forEach((lamp, j) => {
      const lit = i > 10 || (i === 10 && (!j || (s.lines & (1 << (j - 1)))));
      lamp.material.emissive.setHex(lit ? 0x30f8b0 : 0x301400);
    });
    // The Choir is a PA network staged by phase10-staging, not a lone actor.
    const fieldTarget = p.local?.campaign && p.local.fieldTarget;
    const arena = fieldTarget || target;
    drawBoss(p, arena?.boss === 'B08' ? null : arena, s, dt);
    marker.visible = !!target;
    if (target) {
      at(marker, target, 1.9 + 0.09 * Math.sin(s.ticks * 0.05));
      marker.rotation.y = s.ticks * 0.025;
    }
    smoke.visible = s.smoke > 0;
    smoke.material.opacity = Math.min(0.6, s.smoke / 180);
    for (const [q, g] of fixtures)
      g.visible =
        distance(p, q) < 100 &&
        !(
          (q.id === 'pack' && i > 0) ||
          (q.id === 'hatch' && i > 5) ||
          (q.id === 'shutter' && i > 4)
        );
    windows.forEach(
      (w, j) =>
        (w.position.y = i > 12 + j && !opening.choices.includes('window' + (j + 1)) ? 2.25 : 0.54),
    );
    const cast = castPositions(s, opening, ladder);
    people.forEach((m, j) => {
      m.visible = distance(p, cast[j]) < 55 && (j !== 2 || i >= 15);
      if (!m.visible) return;
      const moving = j === 0 && s.moving;
      const fear = s.mood?.[j]?.fear ?? 0;
      const cue = !s.hurt && s.cues?.[0];
      const reach = j === 0 && cue?.id === 'hatch' ? Math.sin(Math.PI * Math.min(1,cue.cursor/90)) : 0;
      const gesture = j === 0 && s.signal ? Math.sin(Math.PI*s.signal/60) : 0;
      const swing = moving ? Math.sin(s.ticks * 0.22) : 0;
      const tilt = (name, angle) => {
        const joint = joints[j][name];
        if (!joint) return;
        joint.bone.quaternion.copy(joint.rest);
        joint.bone.rotateX(angle);
      };
      const pose = openingPose(j, s.ticks, i, moving, cue);
      tilt('Forearm_R', pose.elbow);
      tilt('Forearm_L', pose.left);
      tilt('Head', pose.nod + 0.05 * Math.sin(s.ticks * 0.045 + j));
      tilt('Chest', fear * 0.16 + 0.02 * Math.cos(s.ticks * 0.037 + j));
      tilt('Thigh_L', swing * 0.47);
      tilt('Thigh_R', -swing * 0.47);
      tilt('Shin_L', Math.max(0, -swing) * 0.42);
      tilt('Shin_R', Math.max(0, swing) * 0.42);
      tilt('UpperArm_L', j === 2 ? 1.5 : -swing * 0.26 + gesture + reach * 0.8);
      tilt('UpperArm_R', j === 2 ? 1.3 : j === 1 ? 0.44 : i >= 6 ? 0.19 : 0.07);
      at(m, cast[j], j === 2 ? 1.8 : j === 1 && opening.stranded ? 3 : 0);
      const desired = moving && Number.isFinite(s.heading) ? s.heading : Math.atan2(p.x - cast[j].x, cast[j].z - p.z);
      const delta = desired - m.rotation.y;
      const turn = Math.atan2(Math.sin(delta),Math.cos(delta));
      m.rotation.y += Math.max(-dt*4, Math.min(dt*4, turn));
      faces[j](s,i,turn);
    });
    const needed=new Set(s.walkers.map(w=>w.kind).filter(k=>k && k!=='Walker'));
    while(crowd.length>s.walkers.length) unload(crowd.pop());
    for(const kind of needed){
      const key='districts/INF'+String(kinds.indexOf(kind)+1).padStart(2,'0');
      if(!requested.has(kind)){
        requested.set(kind,key);
        stream.request(key,'wave',p).then(asset=>{
          if(!asset) requested.delete(kind);
        }).catch(error=>{requested.delete(kind); console.warn('Infected asset unavailable',error);});
      }
    }
    s.walkers.forEach((w, j) => {
      const source=stream?.get(requested.get(w.kind))??art.walker;
      if (crowd[j]?.source!==source) {
        if(crowd[j]) unload(crowd[j]);
        const m = clone(source);
        dress(m, j);
        actors.push(m);
        set.add(m);
        crowd[j] = { m, source, mixer: new T.AnimationMixer(m) };
      }
      const c = crowd[j];
      c.m.visible = distance(p, w) < 52;
      if (!c.m.visible) return;
      at(c.m, w);
      // Follow the shortest arc across the yaw seam. Keep the final heading on death.
      const targetYaw=Math.PI-w.yaw;
      c.heading ??= targetYaw;
      if (w.hp>0) {
        const delta=targetYaw-c.heading;
        c.heading+=Math.atan2(Math.sin(delta),Math.cos(delta))*(1-Math.exp(-dt*(w.windup?22:11)));
      }
      c.m.rotation.y=c.heading;
      if (w.hp <= 0) {
        c.mixer.timeScale = 0;
        animate(c, w, dt);
        return;
      }
      if (c.body) {
        const rig = c.m.getObjectByName('pelvis')?.parent?.parent;
        if (!rig || !c.origin) return;
        rig.position.copy(c.origin);
        rig.quaternion.identity();
        c.body = null;
        c.mixer.timeScale = 1;
        c.pose = null;
      }
      if (c.pose !== w.pose) {
        const library=source===art.walker?clips:source.animations;
        const find=pose=>library.find(a=>a.name.endsWith('_'+pose));
        const clip=find(w.pose) ?? find(w.pose==='Run'?'Walk':w.pose.startsWith('Hit_')?'Stagger':'Idle');
        if (clip) {
          c.action?.fadeOut(0.12);
          c.action = c.mixer.clipAction(clip);
          const action=c.action.reset();
          action.timeScale=1;
          if (w.pose==='Attack') {
            action.setDuration((specs[w.kind] ?? specs.Walker).ticks/60);
            action.setLoop(T.LoopOnce,1);
            action.clampWhenFinished=true;
          } else if (w.pose==='Idle' || w.pose==='Walk') {
            // Give each body a stable gait phase instead of marching in lockstep.
            action.time=clip.duration*((j*.618034)%1);
          }
          action.fadeIn(.12).play();
        }
        c.pose = w.pose;
      }
      animate(c, w, dt);
    });
    for(const [kind,key] of requested) if(!needed.has(kind)){
      stream.release(key,'wave');
      requested.delete(kind);
    }
  };
}
