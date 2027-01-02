// Live Three.js hero prop staging & Blender GLB loader for Second Bell side stories (S01-S24).
// Consumes the 24 self-contained GLBs exported by blender/scripts/side_stories_props.py
// (data/props/s01.glb .. s24.glb) with clean fallback geometry and branch-exclusive visual closes.
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import phase1Jobs from './phase1-jobs.json';
import phase2Jobs from './data/phase2/jobs.json';
import phase3Jobs from './data/phase3/jobs.json';
import phase4Jobs from './phase4-jobs.json';
import phase5Jobs from './phase5-jobs.json';
import phase6Jobs from './phase6-jobs.json';
import phase7Jobs from './phase7-jobs.json';
import { resolveSideStoryPropState } from './side-stories-field.js';

export const ALL_SIDE_JOBS = [
  ...phase1Jobs,
  ...phase2Jobs,
  ...phase3Jobs,
  ...phase4Jobs,
  ...phase5Jobs,
  ...phase6Jobs,
  ...phase7Jobs,
];

function findPropAnchor(job) {
  const tasks = job.tasks ?? [];
  // Stage the hero prop at the primary physical interaction stop (usually task index 1 or last).
  return tasks[Math.min(1, Math.max(0, tasks.length - 1))] ?? tasks[0] ?? { x: 1000, z: 1000 };
}

function makeFallback(code) {
  const g = new T.Group();
  g.name = `Fallback_${code}`;
  const plinth = new T.Mesh(
    new T.BoxGeometry(1.05, 0.05, 0.65),
    new T.MeshStandardMaterial({ color: 0x242628, roughness: 0.78 }),
  );
  plinth.position.y = 0.025;
  const crate = new T.Mesh(
    new T.BoxGeometry(0.45, 0.36, 0.35),
    new T.MeshStandardMaterial({ color: 0x7a5c3a, roughness: 0.72 }),
  );
  crate.position.y = 0.23;
  const tag = new T.Mesh(
    new T.BoxGeometry(0.18, 0.14, 0.04),
    new T.MeshStandardMaterial({ color: 0xd6b050, roughness: 0.45 }),
  );
  tag.position.set(0, 0.48, 0);
  g.add(plinth, crate, tag);
  return g;
}

function outcomeFor(state, num) {
  const v = state?.side?.[num] ?? state?.side?.[`S${String(num).padStart(2, '0')}`];
  return typeof v === 'string' ? v : 'Unstarted';
}

function progressFor(state, job) {
  const num = Number(job.id.slice(1));
  if (num <= 8) return state?.travel?.opening?.jobs?.[num - 1] ?? 0;
  if (num <= 14) return state?.phase4?.jobs?.[num - 9] ?? 0;
  if (num <= 18) return state?.phase5?.jobs?.[num - 15] ?? 0;
  if (num <= 22) return state?.phase6?.jobs?.[num - 19] ?? 0;
  return state?.phase7?.jobs?.[num - 23] ?? 0;
}

function applyPropAnimation(entry, ps, timeSec) {
  const root = entry.model;
  if (!root) return;
  const get = (name) => entry.parts.get(name);
  const { showBranchA: isA, showBranchB: isB, progress, sideCode } = ps;

  if (sideCode === 'S01') {
    for (const k of ['frost_left', 'frost_right']) {
      const m = get(k);
      if (m) m.scale.set(ps.frostScale, 1, ps.frostScale);
    }
  } else if (sideCode === 'S02') {
    const key = get('key_spin');
    if (key) key.rotation.z = ps.keySpinAngle;
    for (let i = 0; i < 5; i++) {
      const p = get(`gate_picket_${i}`);
      if (p) p.visible = !isA;
    }
  } else if (sideCode === 'S03') {
    for (let i = 1; i <= 3; i++) {
      const h = get(`shutter_handle_${i}`);
      if (h) h.position.y = 0.22 + (i - 1) * 0.03 + ps.shutterPulse * (i % 2 ? 1 : -1);
    }
  } else if (sideCode === 'S04') {
    const sheet = get('census_sheet');
    if (sheet?.material) {
      sheet.material.transparent = ps.sheetTranslucent;
      sheet.material.opacity = ps.sheetTranslucent ? 0.72 : 1.0;
    }
    const folio = get('dry_folio');
    if (folio) folio.visible = !isA;
  } else if (sideCode === 'S05') {
    const arm = get('pointer_arm');
    if (arm) arm.rotation.y = isA || isB ? 0.14 : Math.sin(timeSec * 1.6) * 0.08;
    const gov = get('governor_plate');
    if (gov) gov.visible = !isB;
  } else if (sideCode === 'S06') {
    const hi = get('flag_high');
    const lo = get('flag_low');
    if (hi) hi.visible = !isB;
    if (lo) lo.visible = !isA;
  } else if (sideCode === 'S07') {
    for (let i = 0; i < 5; i++) {
      const w = get(`net_weight_${i}`);
      if (w) w.position.y = 0.15 + Math.sin(timeSec * 2.4 + i * 0.7) * 0.012;
    }
    for (let i = 0; i < 3; i++) {
      const c = get(`lifeline_coil_${i}`);
      if (c) c.visible = !isA;
    }
  } else if (sideCode === 'S08') {
    const pad = get('stamp_pad');
    const rib = get('dock_ribbon');
    if (pad) pad.visible = !isB;
    if (rib) rib.visible = !isA;
  } else if (sideCode === 'S09') {
    const hook = get('crane_hook');
    if (hook) hook.visible = !isA;
  } else if (sideCode === 'S10') {
    const lid = get('pay_tin_lid');
    if (lid) lid.rotation.x = isA || isB ? -0.65 : -0.35 + Math.sin(timeSec * 0.8) * 0.08;
    const coat = get('thermal_coat');
    if (coat) coat.visible = !isA;
  } else if (sideCode === 'S11') {
    const cup5 = get('bell_cup_5');
    if (cup5) cup5.rotation.x = ps.bellCup5Tilt;
    const shade = get('green_shade');
    const latch = get('balcony_latch');
    if (shade) shade.visible = !isB;
    if (latch) latch.visible = !isA;
  } else if (sideCode === 'S12') {
    const cur = get('curtain_panel');
    if (cur) cur.scale.y = ps.curtainOpen ? 0.35 : 1.0;
  } else if (sideCode === 'S13') {
    const dial = get('loop_dial');
    if (dial) dial.rotation.z = isA ? Math.PI * 0.5 : 0;
  } else if (sideCode === 'S14') {
    const ring = get('false_border_ring');
    if (ring) {
      const s = progress >= 1 ? 0.45 : 1.0;
      ring.scale.set(s, 1, s);
    }
    const seal = get('declaration_seal');
    if (seal) seal.visible = !isB;
  } else if (sideCode === 'S16') {
    const p1 = get('range_pole_1');
    const p2 = get('range_pole_2');
    if (p1) p1.rotation.z = isA || isB ? 0 : 0.08;
    if (p2) p2.rotation.z = isA || isB ? 0 : -0.05;
  } else if (sideCode === 'S17') {
    const cloth = get('stretcher_cloth');
    if (cloth) cloth.visible = !isA;
  } else if (sideCode === 'S18') {
    const kc = get('key_clinic_ribbon');
    const km = get('key_communal_ribbon');
    if (kc) kc.visible = !isB;
    if (km) km.visible = !isA;
  } else if (sideCode === 'S19') {
    for (let i = 1; i <= 3; i++) {
      const cap = get(`snow_cap_${i}`);
      if (cap) cap.visible = i > Math.floor(ps.snowRevealRatio * 3);
    }
    const pen = get('storm_pennant');
    if (pen) pen.rotation.z = Math.sin(timeSec * 3.0) * 0.14;
  } else if (sideCode === 'S21') {
    const book = get('guestbook_lining');
    if (book) book.rotation.y = Math.sin(timeSec * 1.1) * 0.10;
    for (let i = 1; i <= 3; i++) {
      const sh = get(`luminous_sheet_${i}`);
      if (sh) sh.visible = !isA;
    }
  } else if (sideCode === 'S22') {
    const rope = get('test_rope');
    if (rope) rope.rotation.z = (isA ? 0.04 : 0.18) * Math.sin(timeSec * 1.8);
    for (let i = 1; i <= 3; i++) {
      const rl = get(`roller_${i}`);
      if (rl) rl.visible = !isA;
    }
  } else if (sideCode === 'S23') {
    const obs = get('observer_marker');
    const tape = get('reflective_tape');
    if (obs) obs.visible = !isB;
    if (tape) tape.visible = !isA;
  } else if (sideCode === 'S24') {
    const cyl = get('speech_cylinder');
    if (cyl) cyl.rotation.x = ps.cylinderSpin;
    const lamp = get('interrupt_lamp');
    if (lamp?.material && 'emissiveIntensity' in lamp.material) {
      lamp.material.emissiveIntensity = isB ? 0.05 : 0.85;
    }
  }
}

/**
 * Mounts all 24 side-story hero props (S01-S24) in Karst Valley world space (+X east, -Z north).
 * Streams GLBs lazily on proximity and falls back cleanly if unavailable.
 */
export function stageSideStories(scene, world) {
  const root = new T.Group();
  root.name = 'SideStories_HeroProps';
  scene.add(root);

  const loader = typeof window !== 'undefined' ? new GLTFLoader() : null;
  const entries = ALL_SIDE_JOBS.map((job) => {
    const anchor = findPropAnchor(job);
    const holder = new T.Group();
    holder.name = `SideProp_${job.id}`;
    holder.position.set(anchor.x, world.ground(anchor.x, anchor.z), -anchor.z);
    const fallback = makeFallback(job.id);
    holder.add(fallback);
    root.add(holder);
    return {
      job,
      num: Number(job.id.slice(1)),
      anchor,
      holder,
      fallback,
      model: null,
      loading: false,
      parts: new Map(),
    };
  });

  function loadEntry(entry) {
    if (!loader || entry.loading || entry.model) return;
    entry.loading = true;
    const url = `./data/props/${entry.job.id.toLowerCase()}.glb`;
    loader.load(
      url,
      (gltf) => {
        const model = gltf.scene;
        model.name = `GLB_${entry.job.id}`;
        model.traverse((obj) => {
          if (obj.name) entry.parts.set(obj.name, obj);
          if (obj.isMesh) {
            obj.castShadow = true;
            obj.receiveShadow = true;
          }
        });
        entry.holder.remove(entry.fallback);
        entry.holder.add(model);
        entry.model = model;
      },
      undefined,
      () => {
        // Keep procedural fallback if running outside full staged web assets.
        entry.loading = false;
      },
    );
  }

  return function updateSideStories(player, state, timeSec = 0) {
    for (const entry of entries) {
      const dist = Math.hypot((player?.x ?? 0) - entry.anchor.x, (player?.z ?? 0) - entry.anchor.z);
      entry.holder.visible = dist < 130;
      if (!entry.holder.visible) continue;
      if (dist < 110 && !entry.model && !entry.loading) loadEntry(entry);
      const outcome = outcomeFor(state, entry.num);
      const progress = progressFor(state, entry.job);
      const ps = resolveSideStoryPropState(entry.job.id, outcome, progress, timeSec);
      applyPropAnimation(entry, ps, timeSec);
    }
  };
}
