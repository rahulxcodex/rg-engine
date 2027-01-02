import * as T from 'three';

// Live production-check specifications & articulated rig bindings for all 10 Second Bell bosses (B01–B10).
// Matches games/zombie-survival/story-mode/plan/Second-Bell-Field-Inventory.md verbatim.
export const BOSS_PERFORMANCE_SPECS = Object.freeze({
  B01: {
    id: 'B01',
    name: 'The Conductor',
    beat: 'M08',
    anchor: 'K4',
    glb: 'p5_boss_b01_conductor.glb',
    archetype: 'single_humanoid',
    targetHeightM: 2.14,
    brief: 'Navy half cape, torn cap visor, punch at wrist and hinged lantern. Rig punch jaw, lantern arc and two independent shoulder plates. Animate checking air after containment.',
    requiredParts: ['navy_half_cape', 'torn_cap_visor', 'punch_jaw_upper', 'punch_jaw_lower', 'hinged_lantern', 'lantern_arc', 'shoulder_plate_l', 'shoulder_plate_r'],
  },
  B10: {
    id: 'B10',
    name: 'The Wax Keeper',
    beat: 'S08',
    anchor: 'L3',
    glb: 'p5_boss_b10_waxkeeper.glb',
    archetype: 'single_humanoid',
    targetHeightM: 2.08,
    brief: 'Wax-dripped customs smock, raised vermilion sleeve, broad rectangular stamp and pocket watch. Add desk-contact and missed-stamp clips. Leave red rectangles on blank paper.',
    requiredParts: ['wax_dripped_smock', 'raised_vermilion_sleeve', 'broad_rect_stamp', 'pocket_watch', 'desk_paper', 'red_rect_stamps'],
  },
  B02: {
    id: 'B02',
    name: 'Net Mother',
    beat: 'M12',
    anchor: 'L2',
    glb: 'p5_boss_b02_netmother.glb',
    archetype: 'single_humanoid',
    targetHeightM: 2.12,
    brief: 'Waterlogged ochre skirt, asymmetric cork collar and gray float cords. Weight three float chains separately. Animate bubble sweep, missed grip and slack-net drift.',
    requiredParts: ['ochre_skirt', 'asymmetric_cork_collar', 'gray_float_cords', 'float_chain_1', 'float_chain_2', 'float_chain_3', 'bubble_sweep_rings'],
  },
  B03: {
    id: 'B03',
    name: 'The Usher',
    beat: 'M16',
    anchor: 'F4',
    glb: 'p5_boss_b03_usher.glb',
    archetype: 'single_humanoid',
    targetHeightM: 2.14,
    brief: 'Plum tails, ticket-white gloves and a dragging velvet braid. Rig cane tip and rope buckles. Record the same cane tap against wood and tile.',
    requiredParts: ['plum_tail_l', 'plum_tail_r', 'ticket_white_glove_l', 'ticket_white_glove_r', 'dragging_velvet_braid', 'rigged_cane_tip', 'rope_buckle_l', 'rope_buckle_r'],
    audioCues: { wood: 'cane_tap_wood', tile: 'cane_tap_tile' },
  },
  B09: {
    id: 'B09',
    name: 'White Dog',
    beat: 'S15',
    anchor: 'E3',
    glb: 'p5_boss_b09_whitedog.glb',
    archetype: 'single_humanoid',
    targetHeightM: 1.55,
    brief: 'Humanoid rescuer on all fours, lime dust on a square frame, empty leash and two shiny clasps. Separate harness pickup. Show a bare human palm before the rush.',
    requiredParts: ['lime_dust_frame', 'empty_leash', 'clasp_l', 'clasp_r', 'harness_pickup', 'bare_human_palm'],
  },
  B04: {
    id: 'B04',
    name: 'The Rigger',
    beat: 'M20',
    anchor: 'A3',
    glb: 'p5_boss_b04_rigger.glb',
    archetype: 'single_humanoid',
    targetHeightM: 2.24,
    brief: 'Oversized chalk hood, one hanging boot and orange hoist hook. Separate line attachment above spine from body root. Add four-second suspended recovery and loose-chain pass.',
    requiredParts: ['oversized_chalk_hood', 'hanging_boot', 'orange_hoist_hook', 'overhead_line_anchor', 'hoist_line_cable', 'loose_chain_sweep'],
  },
  B05: {
    id: 'B05',
    name: 'The Bathers',
    beat: 'M24',
    anchor: 'C3',
    glb: 'p5_boss_b05_bathers.glb',
    archetype: 'trio_group',
    targetHeightM: 2.0,
    brief: 'Instance three swimmers with distinct cap stripes and torn lane numbers. Separate rise curves and lane ropes. Keep heads below water until their individual ripple.',
    requiredParts: ['swimmer_cap_1', 'swimmer_cap_2', 'swimmer_cap_3', 'lane_bib_1', 'lane_bib_2', 'lane_bib_3', 'lane_ropes', 'water_surface', 'lane_ripples'],
  },
  B06: {
    id: 'B06',
    name: 'The Apron',
    beat: 'M28',
    anchor: 'H3',
    glb: 'p5_boss_b06_apron.glb',
    archetype: 'single_humanoid',
    targetHeightM: 2.28,
    brief: 'Charred leather skirt of independently swinging plates. Expose two bright rivet groups, one dragging shoe and a cooled dark surface swap after each curtain.',
    requiredParts: ['leather_skirt_plates', 'rivet_group_l', 'rivet_group_r', 'dragging_shoe', 'cooling_floor_glow'],
  },
  B07: {
    id: 'B07',
    name: 'The Coupled',
    beat: 'M32',
    anchor: 'K1',
    glb: 'p5_boss_b07_coupled.glb',
    archetype: 'duo_group',
    targetHeightM: 2.1,
    brief: 'Make two bodies with unequal coats and opposite limp cycles. Pin one deforming safety line to two waist shackles. Rig a third midpoint to the hook at capture.',
    requiredParts: ['coat_long_l', 'coat_short_r', 'waist_shackle_l', 'waist_shackle_r', 'deforming_safety_line', 'capture_hook_pin', 'midpoint_node'],
  },
  B08: {
    id: 'B08',
    name: 'The Choir',
    beat: 'M39',
    anchor: 'D4-D1',
    glb: 'p5_boss_b08_choir.glb',
    archetype: 'gantry_rig',
    targetHeightM: 4.1,
    brief: 'Use gantry geometry and crowd instances. Split cone, needle, shutters, loose tape and plug. Animate tension and white bars in sync. Keep the mouth of the live horn visible from the high path.',
    requiredParts: ['crowd_instances', 'split_horn_cone', 'gauge_needle', 'blast_shutters', 'loose_tape_strip', 'feed_plug', 'white_bars', 'tension_chain'],
  },
});

const WORLD_X = new T.Vector3(1, 0, 0);
const WORLD_Y = new T.Vector3(0, 1, 0);
const WORLD_Z = new T.Vector3(0, 0, 1);

function makeMesh(name, geometry, color, opts = {}) {
  const mat = opts.material ?? new T.MeshStandardMaterial({
    color,
    roughness: opts.roughness ?? 0.68,
    metalness: opts.metalness ?? 0.08,
    emissive: opts.emissive ?? 0x000000,
    emissiveIntensity: opts.emissiveIntensity ?? 0,
    transparent: opts.transparent ?? false,
    opacity: opts.opacity ?? 1,
    side: opts.doubleSided ? T.DoubleSide : T.FrontSide,
    map: opts.map ?? null,
  });
  const mesh = new T.Mesh(geometry, mat);
  mesh.name = `bossperf_${name}`;
  if (opts.pos) mesh.position.set(...opts.pos);
  if (opts.rot) mesh.rotation.set(...opts.rot);
  return mesh;
}

function makeLaneNumberTexture(num, accent) {
  if (typeof document === 'undefined') return null;
  const c = document.createElement('canvas');
  c.width = 128;
  c.height = 128;
  const ctx = c.getContext('2d');
  ctx.fillStyle = '#e7e2d4';
  ctx.fillRect(0, 0, 128, 128);
  // Torn corner notch
  ctx.fillStyle = '#1b2229';
  ctx.beginPath();
  ctx.moveTo(96, 0);
  ctx.lineTo(128, 0);
  ctx.lineTo(128, 36);
  ctx.lineTo(106, 22);
  ctx.closePath();
  ctx.fill();
  // Top stripe
  ctx.fillStyle = accent;
  ctx.fillRect(0, 0, 128, 22);
  ctx.fillStyle = '#161b20';
  ctx.font = 'bold 84px sans-serif';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(String(num), 62, 74);
  const tex = new T.CanvasTexture(c);
  tex.colorSpace = T.SRGBColorSpace;
  return tex;
}

function findBone(model, candidates) {
  for (const name of candidates) {
    const b = model.getObjectByName(name);
    if (b) return b;
  }
  return null;
}

function collectDisposables(root) {
  const geos = new Set();
  const mats = new Set();
  const texs = new Set();
  root.traverse((o) => {
    if (o.name?.startsWith('bossperf_')) {
      if (o.geometry) geos.add(o.geometry);
      if (o.material) {
        const list = Array.isArray(o.material) ? o.material : [o.material];
        for (const m of list) {
          mats.add(m);
          if (m.map) texs.add(m.map);
        }
      }
    }
  });
  return { geos, mats, texs };
}

function snapshotRest(model, names) {
  const map = new Map();
  for (const n of names) {
    const b = model.getObjectByName(n);
    if (b) map.set(n, { q: b.quaternion.clone(), p: b.position.clone() });
  }
  return map;
}

function rotateBoneModelAxis(bone, restQ, axis, angleRad) {
  if (!bone || !restQ) return;
  const parent = bone.parent;
  const invParent = new T.Quaternion();
  if (parent) {
    parent.getWorldQuaternion(invParent).invert();
  }
  const dqWorld = new T.Quaternion().setFromAxisAngle(axis, angleRad);
  const qWorldRest = new T.Quaternion();
  if (parent) {
    parent.getWorldQuaternion(qWorldRest).multiply(restQ);
  } else {
    qWorldRest.copy(restQ);
  }
  bone.quaternion.copy(invParent.multiply(dqWorld).multiply(qWorldRest));
}

function attachModelSpace(model, bone, id, name, geo, color, opts = {}) {
  const mesh = makeMesh(`${id}_${name}`, geo, color, { ...opts, pos: null, rot: null });
  model.updateMatrixWorld(true);
  const anchorWorld = bone ? bone.getWorldPosition(new T.Vector3()) : model.getWorldPosition(new T.Vector3());
  const anchorLocal = model.worldToLocal(anchorWorld.clone());
  const rel = opts.pos ?? [0, 0, 0];
  mesh.position.set(anchorLocal.x + rel[0], anchorLocal.y + rel[1], anchorLocal.z + rel[2]);
  if (opts.rot) mesh.rotation.set(...opts.rot);
  model.add(mesh);
  model.updateMatrixWorld(true);
  if (bone) bone.attach(mesh);
  return mesh;
}

function updateLinePoints(line, a, b, sag = 0.0, midOverride = null) {
  const pos = line.geometry.attributes.position;
  const count = pos.count;
  for (let i = 0; i < count; i++) {
    const t = i / (count - 1);
    let x, y, z;
    if (midOverride) {
      // Two-segment V-pin through midpoint freight hook
      if (t <= 0.5) {
        const u = t * 2;
        x = THREE_LERP(a.x, midOverride.x, u);
        y = THREE_LERP(a.y, midOverride.y, u);
        z = THREE_LERP(a.z, midOverride.z, u);
      } else {
        const u = (t - 0.5) * 2;
        x = THREE_LERP(midOverride.x, b.x, u);
        y = THREE_LERP(midOverride.y, b.y, u);
        z = THREE_LERP(midOverride.z, b.z, u);
      }
    } else {
      x = THREE_LERP(a.x, b.x, t);
      y = THREE_LERP(a.y, b.y, t) - sag * Math.sin(t * Math.PI);
      z = THREE_LERP(a.z, b.z, t);
    }
    pos.setXYZ(i, x, y, z);
  }
  pos.needsUpdate = true;
}

function THREE_LERP(a, b, t) {
  return a + (b - a) * t;
}

function makeDynamicLine(name, segments, color) {
  const geo = new T.BufferGeometry();
  geo.setAttribute('position', new T.BufferAttribute(new Float32Array((segments + 1) * 3), 3));
  const mat = new T.LineBasicMaterial({ color, linewidth: 2 });
  const line = new T.Line(geo, mat);
  line.name = `bossperf_${name}`;
  line.frustumCulled = false;
  return line;
}

/**
 * Binds live articulated props, phase swaps, recovery poses, and non-damage visual tells
 * onto a loaded P5 boss GLB scene (`p5_boss_b01_conductor.glb` .. `p5_boss_b10_waxkeeper.glb`).
 */
export function bindBossPerformance(model, bossId) {
  const spec = BOSS_PERFORMANCE_SPECS[bossId];
  if (!spec) throw new Error('Unknown boss performance id: ' + bossId);

  model.updateMatrixWorld(true);
  // Zero any lineup rig offsets baked into export scene roots so model sits centered on stage.
  model.traverse((o) => {
    if (o.name?.endsWith('_Rig')) {
      o.position.x = 0;
      o.position.z = 0;
    }
  });
  model.updateMatrixWorld(true);

  const parts = {};
  const added = [];
  const track = (obj, key) => {
    if (key) parts[key] = obj;
    added.push(obj);
    return obj;
  };
  const registerRoot = (key, obj) => {
    model.add(obj);
    return track(obj, key);
  };
  const attach = (key, bone, geo, color, opts = {}) => {
    const m = attachModelSpace(model, bone, bossId, key, geo, color, opts);
    return track(m, key);
  };

  // Capture base bone rests for model-space flexion / quadruped / limp / air-check poses.
  const trackedBones = [
    'pelvis', 'spine_01', 'spine_02', 'spine_03', 'neck_01', 'head',
    'clavicle_l', 'clavicle_r',
    'upperarm_l', 'upperarm_r', 'lowerarm_l', 'lowerarm_r', 'hand_l', 'hand_r',
    'thigh_l', 'thigh_r', 'calf_l', 'calf_r', 'foot_l', 'foot_r',
    'Unit_L', 'Unit_R', 'GroupCenter', 'Needle', 'Shutter_L',
  ];
  const restBones = snapshotRest(model, trackedBones);
  if (bossId === 'B05') {
    // Re-center B05's off-center swimmer group (meshes exported around x = -2.30) to x = 0.
    model.traverse((o) => {
      if (o.name?.endsWith('_Rig')) o.position.x = 2.3;
    });
    model.updateMatrixWorld(true);
  }
  const restModelY = model.position.y;

  // Store original hot emissives for B06 cooled surface swap.
  const hotMaterials = [];
  const b05Bodies = [];
  const b07Bodies = [];

  if (bossId === 'B01') {
    const spine = findBone(model, ['spine_03', 'spine_02']);
    const head = findBone(model, ['head']);
    const handL = findBone(model, ['hand_l']);
    const handR = findBone(model, ['hand_r']);
    const clavL = findBone(model, ['clavicle_l', 'upperarm_l']);
    const clavR = findBone(model, ['clavicle_r', 'upperarm_r']);
    // Navy half cape draped off left shoulder / back
    attach('navy_half_cape', spine, new T.BoxGeometry(0.42, 0.68, 0.04), 0x16243d, {
      pos: [-0.07, -0.22, -0.17], rot: [0.14, 0, -0.05], roughness: 0.9,
    });
    // Torn cap visor lip hugging actual cap brim
    const capObj = model.getObjectByName('BOSS_B01_Conductor_Cap');
    const capPos = capObj ? model.worldToLocal(new T.Box3().setFromObject(capObj).getCenter(new T.Vector3())) : null;
    if (capPos) {
      attach('torn_cap_visor', head, new T.BoxGeometry(0.18, 0.02, 0.11), 0x1c1917, {
        pos: [0.01, (capPos.y - model.worldToLocal(head.getWorldPosition(new T.Vector3())).y) - 0.03, 0.11],
        rot: [0.22, -0.08, 0.14], roughness: 0.78,
      });
    } else {
      attach('torn_cap_visor', head, new T.BoxGeometry(0.18, 0.02, 0.11), 0x1c1917, {
        pos: [0.01, 0.10, 0.11], rot: [0.22, -0.08, 0.14], roughness: 0.78,
      });
    }
    // Articulated brass punch jaw at left wrist (hand_r holds the real lantern!)
    attach('punch_jaw_upper', handL, new T.BoxGeometry(0.055, 0.028, 0.13), 0xc79b42, {
      pos: [0, 0.028, 0.08], metalness: 0.85, roughness: 0.32,
    });
    attach('punch_jaw_lower', handL, new T.BoxGeometry(0.055, 0.024, 0.13), 0xb8892f, {
      pos: [0, -0.02, 0.08], metalness: 0.85, roughness: 0.35,
    });
    // Hinged storm lantern mounted onto real right-hand lantern + arc ring telegraph
    const lantern = attach('hinged_lantern', handR, new T.CylinderGeometry(0.052, 0.06, 0.16, 8), 0xffcc6e, {
      pos: [0, -0.15, 0.02], emissive: 0xff9a2e, emissiveIntensity: 1.4, metalness: 0.5, roughness: 0.25,
    });
    parts.lantern_pivot = lantern;
    registerRoot('lantern_arc', makeMesh(`${bossId}_lantern_arc`, new T.TorusGeometry(0.84, 0.026, 8, 32, Math.PI * 0.95), 0xff6228, {
      pos: [0, 1.32, 0.3], rot: [Math.PI * 0.5, 0, Math.PI * 0.05], emissive: 0xff4510, emissiveIntensity: 0.8, transparent: true, opacity: 0.0,
    }));
    // Two independent steel/brass shoulder plates
    attach('shoulder_plate_l', clavL, new T.BoxGeometry(0.22, 0.065, 0.24), 0x626c75, {
      pos: [-0.07, 0.05, 0], rot: [0, 0, 0.24], metalness: 0.72, roughness: 0.38,
    });
    attach('shoulder_plate_r', clavR, new T.BoxGeometry(0.22, 0.065, 0.24), 0x626c75, {
      pos: [0.07, 0.05, 0], rot: [0, 0, -0.24], metalness: 0.72, roughness: 0.38,
    });
  } else if (bossId === 'B10') {
    const spine = findBone(model, ['spine_02', 'spine_01']);
    const pelvis = findBone(model, ['pelvis']);
    const armR = findBone(model, ['lowerarm_r', 'upperarm_r']);
    const handR = findBone(model, ['hand_r']);
    // Tailored open-shoulder wax-dripped customs apron/smock front panel (preserves real suit arms!)
    attach('wax_dripped_smock', spine, new T.BoxGeometry(0.32, 0.72, 0.032), 0x5f5a4e, {
      pos: [0, -0.16, 0.14], roughness: 0.88,
    });
    // Crimson wax drips down front smock
    for (let d = 0; d < 4; d++) {
      attach(`wax_drip_${d}`, spine, new T.CylinderGeometry(0.012, 0.018, 0.11 + d * 0.025, 6), 0xa61c22, {
        pos: [-0.09 + d * 0.06, -0.02 - d * 0.04, 0.165], roughness: 0.32,
      });
    }
    // Raised vermilion sleeve cuff aligned directly onto lowerarm_r
    attach('raised_vermilion_sleeve', armR, new T.CylinderGeometry(0.064, 0.06, 0.18, 10), 0xd9381e, {
      pos: [0, 0, 0], rot: [Math.PI * 0.5, 0, 0], emissive: 0x6e1208, emissiveIntensity: 0.3, roughness: 0.65,
    });
    // Broad rectangular brass-faced customs stamp held cleanly at hand_r
    attach('broad_rect_stamp', handR, new T.BoxGeometry(0.15, 0.075, 0.1), 0xb8862b, {
      pos: [0, -0.02, 0.05], metalness: 0.65, roughness: 0.35,
    });
    // Brass pocket watch hanging at waist
    attach('pocket_watch', pelvis, new T.CylinderGeometry(0.032, 0.032, 0.012, 14), 0xd8b25a, {
      pos: [0.15, -0.04, 0.13], rot: [Math.PI * 0.5, 0, 0], metalness: 0.88, roughness: 0.22,
    });
    // Desk sheet of blank paper + 3 red rectangle wax stamp prints
    registerRoot('desk_paper', makeMesh(`${bossId}_desk_paper`, new T.BoxGeometry(0.68, 0.015, 0.48), 0xede6d3, {
      pos: [0.18, 0.86, 0.64], roughness: 0.92,
    }));
    const stamps = [];
    for (let s = 0; s < 3; s++) {
      const stamp = registerRoot(`red_rect_stamp_${s}`, makeMesh(`${bossId}_red_rect_stamp_${s}`, new T.BoxGeometry(0.13, 0.018, 0.075), 0xb82025, {
        pos: [0.02 + s * 0.16, 0.872, 0.56 + (s % 2) * 0.13], rot: [0, (s - 1) * 0.14, 0], emissive: 0x4d090b, emissiveIntensity: 0.25, roughness: 0.42,
      }));
      stamp.visible = s === 0;
      stamps.push(stamp);
    }
    parts.red_rect_stamps = stamps;
  } else if (bossId === 'B02') {
    const pelvis = findBone(model, ['pelvis']);
    const neck = findBone(model, ['neck_01', 'spine_03']);
    const spine = findBone(model, ['spine_03', 'spine_02']);
    // Waterlogged ochre skirt panels draped cleanly below waist (preserves upper torso/arms!)
    attach('ochre_skirt', pelvis, new T.CylinderGeometry(0.21, 0.34, 0.58, 12, 1, true), 0x9b7a38, {
      pos: [0, -0.32, 0], doubleSided: true, roughness: 0.62,
    });
    // Asymmetric cork collar hugging actual neck/clavicle
    attach('asymmetric_cork_collar', neck, new T.TorusGeometry(0.15, 0.038, 8, 16), 0xa47d50, {
      pos: [0.02, -0.05, 0.01], rot: [Math.PI * 0.48, 0.16, 0.18], roughness: 0.92,
    });
    // Gray wet float cords across chest/shoulders
    attach('gray_float_cords', spine, new T.TorusGeometry(0.19, 0.014, 6, 16), 0x6c757d, {
      pos: [0, -0.05, 0.02], rot: [0.45, 0.22, 0.24], roughness: 0.85,
    });
    // Three separately weighted/animated float chains hanging cleanly from waist
    for (let c = 0; c < 3; c++) {
      const chain = attach(`float_chain_${c + 1}`, pelvis, new T.BoxGeometry(0.028, 0.48 + c * 0.07, 0.028), 0x7e878e, {
        pos: [-0.21 + c * 0.21, -0.32, (c === 1 ? 0.18 : -0.06)], roughness: 0.75,
      });
      const bead = makeMesh(`${bossId}_cork_bead_${c + 1}`, new T.CylinderGeometry(0.044, 0.044, 0.062, 10), 0xc79558, {
        pos: [0, -0.22, 0], roughness: 0.9,
      });
      chain.add(bead);
      added.push(bead);
    }
    // Bubble sweep expanding rings
    const rings = [];
    for (let r = 0; r < 3; r++) {
      const ring = registerRoot(`bubble_ring_${r}`, makeMesh(`${bossId}_bubble_ring_${r}`, new T.TorusGeometry(0.55 + r * 0.28, 0.024, 6, 28), 0xaee6f2, {
        pos: [0, 0.06, 0.25], rot: [Math.PI * 0.5, 0, 0], emissive: 0x3b8ea5, emissiveIntensity: 0.45, transparent: true, opacity: 0.25,
      }));
      rings.push(ring);
    }
    parts.bubble_sweep_rings = rings;
  } else if (bossId === 'B03') {
    const pelvis = findBone(model, ['pelvis']);
    const handL = findBone(model, ['hand_l']);
    const handR = findBone(model, ['hand_r']);
    // Plum tailcoat tails
    attach('plum_tail_l', pelvis, new T.BoxGeometry(0.14, 0.58, 0.025), 0x4b1d3f, {
      pos: [-0.1, -0.32, -0.15], rot: [0.16, 0, -0.08], roughness: 0.88,
    });
    attach('plum_tail_r', pelvis, new T.BoxGeometry(0.14, 0.58, 0.025), 0x4b1d3f, {
      pos: [0.1, -0.32, -0.15], rot: [0.16, 0, 0.08], roughness: 0.88,
    });
    // Crisp ticket-white gloves seated tightly over actual palm joints
    attach('ticket_white_glove_l', handL, new T.BoxGeometry(0.068, 0.075, 0.055), 0xf2eee4, {
      pos: [0, 0, 0], roughness: 0.72,
    });
    attach('ticket_white_glove_r', handR, new T.BoxGeometry(0.068, 0.075, 0.055), 0xf2eee4, {
      pos: [0, 0, 0], roughness: 0.72,
    });
    // Dragging velvet braid trailing across the aisle behind pelvis
    attach('dragging_velvet_braid', pelvis, new T.CylinderGeometry(0.024, 0.03, 1.25, 8), 0x7c1632, {
      pos: [0.1, -0.5, -0.52], rot: [1.18, 0, 0.16], roughness: 0.82,
    });
    // Rigged brass cane tip marker anchored coaxially at cane hand ferrule
    attach('rigged_cane_tip', handR, new T.CylinderGeometry(0.016, 0.02, 0.11, 10), 0xd4aa49, {
      pos: [-0.04, -0.02, 0.02], rot: [0, 0, Math.PI * 0.5], metalness: 0.88, roughness: 0.25,
    });
    // Two breakable brass rope buckles
    attach('rope_buckle_l', pelvis, new T.TorusGeometry(0.056, 0.015, 8, 14), 0xe0b354, {
      pos: [-0.2, 0.04, 0.12], metalness: 0.88, roughness: 0.26, emissive: 0x5c3e08, emissiveIntensity: 0.35,
    });
    attach('rope_buckle_r', pelvis, new T.TorusGeometry(0.056, 0.015, 8, 14), 0xe0b354, {
      pos: [0.2, 0.04, 0.12], metalness: 0.88, roughness: 0.26, emissive: 0x5c3e08, emissiveIntensity: 0.35,
    });
  } else if (bossId === 'B09') {
    const spine = findBone(model, ['spine_03', 'spine_02']);
    const pelvis = findBone(model, ['pelvis']);
    const handL = findBone(model, ['hand_l']);
    // Square lime-dusted rescue frame over shoulders
    attach('lime_dust_frame', spine, new T.BoxGeometry(0.42, 0.36, 0.11), 0xdce4c9, {
      pos: [0, 0.06, -0.14], roughness: 0.94,
    });
    // Empty dangling leash trailing from frame
    attach('empty_leash', spine, new T.CylinderGeometry(0.012, 0.012, 0.72, 6), 0x8f6b47, {
      pos: [0.14, -0.12, 0.24], rot: [0.95, 0.2, 0], roughness: 0.86,
    });
    // Two shiny metal harness clasps (react to inner.claspHp)
    attach('clasp_l', pelvis, new T.BoxGeometry(0.062, 0.038, 0.038), 0xe9eef2, {
      pos: [-0.18, 0.06, 0.09], metalness: 0.92, roughness: 0.18, emissive: 0x627380, emissiveIntensity: 0.4,
    });
    attach('clasp_r', pelvis, new T.BoxGeometry(0.062, 0.038, 0.038), 0xe9eef2, {
      pos: [0.18, 0.06, 0.09], metalness: 0.92, roughness: 0.18, emissive: 0x627380, emissiveIntensity: 0.4,
    });
    // Separate flat harness pickup lying beside rescuer on pit floor
    const pickup = registerRoot('harness_pickup', makeMesh(`${bossId}_harness_pickup`, new T.BoxGeometry(0.42, 0.055, 0.34), 0x86c93a, {
      pos: [0.72, 0.03, 0.18], roughness: 0.72, emissive: 0x3f6e0e, emissiveIntensity: 0.2,
    }));
    pickup.visible = false;
    // Bare pale human palm reveal ahead of rush
    attach('bare_human_palm', handL, new T.BoxGeometry(0.095, 0.11, 0.028), 0xdfb79c, {
      pos: [0, 0, 0.02], roughness: 0.62, emissive: 0x452b1c, emissiveIntensity: 0.18,
    });
  } else if (bossId === 'B04') {
    const head = findBone(model, ['head']);
    const spine = findBone(model, ['spine_03', 'spine_02']);
    const calfL = findBone(model, ['calf_l', 'foot_l']);
    const handR = findBone(model, ['hand_r']);
    // Open-front dusty chalk hood/cowl behind & over head (keeps face clearly visible!)
    attach('oversized_chalk_hood', head, new T.SphereGeometry(0.175, 14, 12, Math.PI * 0.22, Math.PI * 1.56, 0, Math.PI * 0.68), 0xdad7cf, {
      pos: [0, 0.03, -0.02], rot: [-0.28, Math.PI, 0], roughness: 0.96, doubleSided: true,
    });
    // Single detached hanging boot dangling on strap
    attach('hanging_boot', calfL, new T.BoxGeometry(0.11, 0.13, 0.24), 0x352c24, {
      pos: [-0.07, -0.22, 0.04], rot: [0.42, 0.18, -0.35], roughness: 0.85,
    });
    // Bright safety-orange hoist hook
    attach('orange_hoist_hook', handR, new T.TorusGeometry(0.095, 0.024, 8, 18, Math.PI * 1.45), 0xf05d1a, {
      pos: [0, -0.1, 0.06], rot: [0, Math.PI * 0.5, 0.3], metalness: 0.45, roughness: 0.35, emissive: 0x702305, emissiveIntensity: 0.35,
    });
    // SEPARATE overhead line attachment above spine (parented to model root, NOT spine/body)
    registerRoot('overhead_line_anchor', makeMesh(`${bossId}_overhead_line_anchor`, new T.CylinderGeometry(0.12, 0.12, 0.16, 12), 0xf05d1a, {
      pos: [0, 3.05, 0], metalness: 0.65, roughness: 0.35,
    }));
    registerRoot('hoist_line_cable', makeDynamicLine(`${bossId}_hoist_line_cable`, 6, 0xd8dee4));
    // Shin-high loose sweeping chain arc
    registerRoot('loose_chain_sweep', makeMesh(`${bossId}_loose_chain_sweep`, new T.TorusGeometry(1.12, 0.032, 6, 30, Math.PI * 1.15), 0x8b959e, {
      pos: [0, 0.34, 0], rot: [Math.PI * 0.5, 0, 0], metalness: 0.82, roughness: 0.36,
    }));
    parts.spine_ref = spine;
  } else if (bossId === 'B05') {
    // All 3 real swimmers after +2.30 centering offset
    const capColors = [0x1c7fa6, 0xb82936, 0xc78f24];
    const hexStrings = ['#1c7fa6', '#b82936', '#c78f24'];
    const laneXs = [-1.05, 0.0, 1.05];
    const headYs = [1.41, 1.46, 1.62];
    const laneZs = [0.09, -0.11, 0.11];
    ['base', 'base001', 'base002'].forEach((bname, idx) => {
      const m = model.getObjectByName(bname);
      if (m) {
        b05Bodies.push({ idx, mesh: m, basePos: m.position.clone() });
      }
      const cap = registerRoot(`swimmer_cap_${idx + 1}`, makeMesh(`${bossId}_swimmer_cap_${idx + 1}`, new T.SphereGeometry(0.115, 14, 10, 0, Math.PI * 2, 0, Math.PI * 0.56), capColors[idx], {
        pos: [laneXs[idx], headYs[idx], laneZs[idx]], roughness: 0.42,
      }));
      const stripe = makeMesh(`${bossId}_cap_stripe_${idx + 1}`, new T.BoxGeometry(0.036, 0.125, 0.23), 0xf6f3ea, {
        pos: [0, 0.04, 0], roughness: 0.55,
      });
      cap.add(stripe);
      added.push(stripe);
      registerRoot(`lane_bib_${idx + 1}`, makeMesh(`${bossId}_lane_bib_${idx + 1}`, new T.PlaneGeometry(0.22, 0.22), 0xffffff, {
        pos: [laneXs[idx], headYs[idx] - 0.34, laneZs[idx] + 0.18], doubleSided: true, map: makeLaneNumberTexture(idx + 1, hexStrings[idx]), roughness: 0.8,
      }));
    });
    // Translucent pool water surface + 3 individual lane warning ripples
    registerRoot('water_surface', makeMesh(`${bossId}_water_surface`, new T.PlaneGeometry(4.2, 2.8), 0x1e5c78, {
      pos: [0, 0.96, 0], rot: [-Math.PI * 0.5, 0, 0], transparent: true, opacity: 0.42, roughness: 0.18, doubleSided: true,
    }));
    const ripples = [];
    for (let i = 0; i < 3; i++) {
      ripples.push(registerRoot(`lane_ripple_${i + 1}`, makeMesh(`${bossId}_lane_ripple_${i + 1}`, new T.TorusGeometry(0.42, 0.024, 6, 24), 0xc4f2ff, {
        pos: [laneXs[i], 0.98, laneZs[i]], rot: [Math.PI * 0.5, 0, 0], emissive: 0x3ba8c4, emissiveIntensity: 0.5, transparent: true, opacity: 0.18,
      })));
    }
    parts.lane_ripples = ripples;
    // Two floating lane divider ropes (drop cleanly on containment)
    const ropes = [];
    for (let r = 0; r < 2; r++) {
      ropes.push(registerRoot(`lane_rope_${r + 1}`, makeMesh(`${bossId}_lane_rope_${r + 1}`, new T.CylinderGeometry(0.03, 0.03, 2.6, 8), 0xd85a3a, {
        pos: [-0.525 + r * 1.05, 0.99, 0], rot: [Math.PI * 0.5, 0, 0], roughness: 0.72,
      })));
    }
    parts.lane_ropes = ropes;
  } else if (bossId === 'B06') {
    const pelvis = findBone(model, ['pelvis']);
    const spine = findBone(model, ['spine_02', 'spine_03']);
    const footR = findBone(model, ['foot_r', 'calf_r']);
    model.traverse((o) => {
      if (!o.isMesh) return;
      const mats = Array.isArray(o.material) ? o.material : [o.material];
      for (const m of mats) {
        if (m?.name && (m.name.includes('HotSteel') || m.name.includes('WeakOrange'))) {
          hotMaterials.push({
            mat: m,
            color: m.color.clone(),
            emissive: m.emissive.clone(),
            emissiveIntensity: m.emissiveIntensity,
            roughness: m.roughness,
          });
        }
      }
    });
    // Charred leather skirt of 6 independently swinging plates tucked snugly around waist
    const skirtPlates = [];
    for (let i = 0; i < 6; i++) {
      const ang = (i / 6) * Math.PI * 2;
      const plate = attach(`skirt_plate_${i}`, pelvis, new T.BoxGeometry(0.16, 0.36, 0.028), 0x2d221c, {
        pos: [Math.sin(ang) * 0.21, -0.2, Math.cos(ang) * 0.21], rot: [0, ang, 0], roughness: 0.86, metalness: 0.15,
      });
      skirtPlates.push(plate);
    }
    parts.leather_skirt_plates = skirtPlates;
    // Two bright exposed rivet groups
    attach('rivet_group_l', spine, new T.BoxGeometry(0.11, 0.11, 0.055), 0xffa630, {
      pos: [-0.14, 0.08, 0.22], emissive: 0xff6b12, emissiveIntensity: 1.15, metalness: 0.85, roughness: 0.25,
    });
    attach('rivet_group_r', spine, new T.BoxGeometry(0.11, 0.11, 0.055), 0xffa630, {
      pos: [0.14, 0.08, 0.22], emissive: 0xff6b12, emissiveIntensity: 1.15, metalness: 0.85, roughness: 0.25,
    });
    // One oversized dragging shoe on right foot
    attach('dragging_shoe', footR, new T.BoxGeometry(0.16, 0.11, 0.32), 0x1e1a18, {
      pos: [0.02, -0.02, 0.04], roughness: 0.9,
    });
    // Orange molten reflection floor glow (dimmed as bays are cooled)
    registerRoot('cooling_floor_glow', makeMesh(`${bossId}_cooling_floor_glow`, new T.CircleGeometry(1.18, 28), 0xff5a14, {
      pos: [0, 0.02, 0.25], rot: [-Math.PI * 0.5, 0, 0], emissive: 0xff4500, emissiveIntensity: 1.1, transparent: true, opacity: 0.42,
    }));
  } else if (bossId === 'B07') {
    const unitL = findBone(model, ['Unit_L']);
    const unitR = findBone(model, ['Unit_R']);
    const b1 = model.getObjectByName('base002');
    const b2 = model.getObjectByName('base003');
    if (b1) b07Bodies.push(b1);
    if (b2) b07Bodies.push(b2);
    // Unequal coats centered EXACTLY on the real worker bodies (L: x=-0.53, z=0.02 | R: x=+0.52, z=-0.19)
    registerRoot('coat_long_l', makeMesh(`${bossId}_coat_long_l`, new T.CylinderGeometry(0.20, 0.27, 0.98, 12, 1, true), 0x223042, {
      pos: [-0.53, 0.72, 0.02], doubleSided: true, roughness: 0.88,
    }));
    registerRoot('coat_short_r', makeMesh(`${bossId}_coat_short_r`, new T.CylinderGeometry(0.19, 0.22, 0.52, 12, 1, true), 0x8d6334, {
      pos: [0.52, 0.98, -0.19], doubleSided: true, roughness: 0.84,
    }));
    // Two waist shackles positioned at inner waist edges
    registerRoot('waist_shackle_l', makeMesh(`${bossId}_waist_shackle_l`, new T.TorusGeometry(0.08, 0.022, 8, 16), 0xe28a2b, {
      pos: [-0.34, 0.88, 0.06], metalness: 0.86, roughness: 0.28, emissive: 0x703404, emissiveIntensity: 0.45,
    }));
    registerRoot('waist_shackle_r', makeMesh(`${bossId}_waist_shackle_r`, new T.TorusGeometry(0.08, 0.022, 8, 16), 0xe28a2b, {
      pos: [0.34, 0.88, -0.06], metalness: 0.86, roughness: 0.28, emissive: 0x703404, emissiveIntensity: 0.45,
    }));
    // Deforming safety line pinned between both waist shackles
    registerRoot('deforming_safety_line', makeDynamicLine(`${bossId}_deforming_safety_line`, 12, 0xdfe4e8));
    // Third midpoint pin node + freight hook rigged at capture
    registerRoot('midpoint_node', makeMesh(`${bossId}_midpoint_node`, new T.SphereGeometry(0.065, 10, 8), 0x62f09a, {
      pos: [0, 0.88, 0.0], emissive: 0x249c54, emissiveIntensity: 0.5,
    }));
    const hook = registerRoot('capture_hook_pin', makeMesh(`${bossId}_capture_hook_pin`, new T.TorusGeometry(0.11, 0.025, 8, 16, Math.PI * 1.4), 0xf2a52c, {
      pos: [0, 2.25, 0.0], metalness: 0.82, roughness: 0.28,
    }));
    hook.visible = false;
    parts.unitL_ref = unitL;
    parts.unitR_ref = unitR;
  } else if (bossId === 'B08') {
    // Instanced crowd silhouettes (3 groups of 4 = 12) moving across the gantry/basin approach
    const crowdGeo = new T.CapsuleGeometry(0.16, 0.92, 4, 8);
    const crowdMat = new T.MeshStandardMaterial({ color: 0x1b2229, roughness: 0.9 });
    const crowd = new T.InstancedMesh(crowdGeo, crowdMat, 12);
    crowd.name = `bossperf_${bossId}_crowd_instances`;
    model.add(crowd);
    track(crowd, 'crowd_instances');
    // Split live horn cone (two halves visibly vibrating & aimed toward high walkway sightline)
    const coneGroup = new T.Group();
    coneGroup.name = `bossperf_${bossId}_split_horn_cone`;
    coneGroup.position.set(0, 3.35, 0.92);
    const coneL = makeMesh(`${bossId}_cone_l`, new T.CylinderGeometry(0.56, 0.14, 0.72, 14, 1, true, 0, Math.PI), 0x5c6670, {
      rot: [Math.PI * 0.5, 0, 0], metalness: 0.68, roughness: 0.36, doubleSided: true,
    });
    const coneR = makeMesh(`${bossId}_cone_r`, new T.CylinderGeometry(0.56, 0.14, 0.72, 14, 1, true, Math.PI, Math.PI), 0x5c6670, {
      rot: [Math.PI * 0.5, 0, 0], metalness: 0.68, roughness: 0.36, doubleSided: true,
    });
    coneGroup.add(coneL, coneR);
    parts.cone_l = coneL;
    parts.cone_r = coneR;
    registerRoot('split_horn_cone', coneGroup);
    // Red gauge needle overlaid dead-center on BOSS_B08_GaugeDial_LOD0 [0, 1.44, 0.83]
    registerRoot('gauge_needle', makeMesh(`${bossId}_gauge_needle`, new T.BoxGeometry(0.055, 0.36, 0.04), 0xe62b25, {
      pos: [0.0, 1.44, 0.88], emissive: 0x8f0d0a, emissiveIntensity: 0.85,
    }));
    // Twin closing blast shutters
    const shL = registerRoot('blast_shutter_l', makeMesh(`${bossId}_blast_shutter_l`, new T.BoxGeometry(0.95, 1.85, 0.12), 0x3b4248, {
      pos: [-1.45, 1.15, 0.78], metalness: 0.6, roughness: 0.48,
    }));
    const shR = registerRoot('blast_shutter_r', makeMesh(`${bossId}_blast_shutter_r`, new T.BoxGeometry(0.95, 1.85, 0.12), 0x3b4248, {
      pos: [1.45, 1.15, 0.78], metalness: 0.6, roughness: 0.48,
    }));
    parts.blast_shutters = [shL, shR];
    // Loose fluttering magnetic tape strip
    registerRoot('loose_tape_strip', makeMesh(`${bossId}_loose_tape_strip`, new T.PlaneGeometry(0.11, 1.25), 0x261d18, {
      pos: [0.85, 2.05, 0.92], doubleSided: true, roughness: 0.28, metalness: 0.2,
    }));
    // Detachable local feed plug
    registerRoot('feed_plug', makeMesh(`${bossId}_feed_plug`, new T.CylinderGeometry(0.12, 0.12, 0.34, 12), 0xe39b25, {
      pos: [-1.05, 1.95, 0.96], rot: [Math.PI * 0.5, 0, 0], metalness: 0.6, roughness: 0.34, emissive: 0x6b4104, emissiveIntensity: 0.4,
    }));
    // Four alternating white acoustic bars pulsing in sync with tension chain
    const bars = [];
    for (let i = 0; i < 4; i++) {
      bars.push(registerRoot(`white_bar_${i}`, makeMesh(`${bossId}_white_bar_${i}`, new T.BoxGeometry(0.86, 0.1, 0.08), 0xf6f6f0, {
        pos: [0, 3.05 + i * 0.2, 1.28], emissive: 0xffffff, emissiveIntensity: 0.9, transparent: true, opacity: 0.9,
      })));
    }
    parts.white_bars = bars;
    registerRoot('tension_chain', makeDynamicLine(`${bossId}_tension_chain`, 10, 0xcad0d6));
  }

  let lastState = {};
  const tempObj = new T.Object3D();

  function update(t = 0, encState = {}) {
    const phase = encState.phase ?? 1;
    const warning = Boolean(encState.warning);
    const ready = Boolean(encState.ready);
    const resolution = encState.resolution ?? null;
    const inner = encState.inner ?? {};
    const routeSteps = inner.routeSteps ?? 0;
    const damageHp = inner.damageHp ?? 100;
    const isContained = resolution === 'contained' || resolution === 'evaded';

    const stateSnap = {
      bossId,
      phase,
      warning,
      ready,
      resolution,
      partsAttached: Object.keys(parts).length,
    };

    if (bossId === 'B01') {
      const swing = warning ? Math.sin(t * 7.5) * 0.65 + 0.55 : Math.sin(t * 1.9) * 0.18;
      if (parts.hinged_lantern) {
        parts.hinged_lantern.rotation.z = swing;
        parts.hinged_lantern.material.emissiveIntensity = warning ? 2.4 : isContained ? 0.45 : 1.25;
      }
      if (parts.lantern_arc) {
        parts.lantern_arc.material.opacity = warning ? 0.55 + 0.25 * Math.sin(t * 10) : 0.0;
      }
      const jawGap = warning ? 0.055 : 0.012 + 0.01 * Math.abs(Math.sin(t * 3));
      if (parts.punch_jaw_upper) parts.punch_jaw_upper.rotation.x = -jawGap * 5;
      if (parts.punch_jaw_lower) parts.punch_jaw_lower.rotation.x = jawGap * 5;
      // Independent shoulder plates dislodge on phase progression / damage
      const leftDislodged = phase >= 2 || routeSteps >= 1 || isContained;
      const rightDislodged = phase >= 3 || routeSteps >= 2 || damageHp <= 120 || isContained;
      if (parts.shoulder_plate_l) parts.shoulder_plate_l.rotation.z = leftDislodged ? 0.95 : 0.28 + Math.sin(t * 2) * 0.04;
      if (parts.shoulder_plate_r) parts.shoulder_plate_r.rotation.z = rightDislodged ? -0.95 : -0.28 - Math.sin(t * 2) * 0.04;
      if (parts.navy_half_cape) parts.navy_half_cape.rotation.x = 0.16 + Math.sin(t * 2.4) * 0.08;
      // Animate checking air left/right after containment
      const head = findBone(model, ['head']);
      if (head && restBones.has('head')) {
        rotateBoneModelAxis(head, restBones.get('head').q, WORLD_Y, isContained ? Math.sin(t * 1.4) * 0.58 : 0);
      }
      stateSnap.leftPlateDislodged = leftDislodged;
      stateSnap.rightPlateDislodged = rightDislodged;
      stateSnap.checkingAir = isContained;
    } else if (bossId === 'B10') {
      const armR = findBone(model, ['upperarm_r']);
      const missedStamp = Boolean(encState.missedStamp || ready);
      const deskContact = Boolean(encState.deskContact || warning);
      if (armR && restBones.has('upperarm_r')) {
        const lift = warning ? -1.15 : missedStamp ? 0.55 : Math.sin(t * 1.5) * 0.1;
        rotateBoneModelAxis(armR, restBones.get('upperarm_r').q, WORLD_X, lift);
      }
      if (parts.raised_vermilion_sleeve) {
        parts.raised_vermilion_sleeve.material.emissiveIntensity = warning ? 1.15 : 0.25;
      }
      if (parts.pocket_watch) parts.pocket_watch.rotation.z = Math.sin(t * 3.1) * 0.22;
      const stampedCount = isContained ? 3 : Math.min(3, 1 + routeSteps + (missedStamp ? 1 : 0));
      if (parts.red_rect_stamps) {
        parts.red_rect_stamps.forEach((s, idx) => { s.visible = idx < stampedCount; });
      }
      stateSnap.clipMode = missedStamp ? 'missed_stamp' : deskContact ? 'desk_contact' : 'idle';
      stateSnap.redRectanglesOnPaper = stampedCount;
    } else if (bossId === 'B02') {
      const slack = isContained || Boolean(encState.slackNetDrift);
      const missedGrip = Boolean(ready || encState.missedGrip);
      // Three separately weighted/phase-offset float chains
      const freqs = [1.8, 2.35, 1.45];
      const amps = slack ? [0.42, 0.56, 0.34] : warning ? [0.35, 0.45, 0.28] : [0.14, 0.2, 0.12];
      for (let i = 0; i < 3; i++) {
        const ch = parts[`float_chain_${i + 1}`];
        if (ch) {
          ch.rotation.z = Math.sin(t * freqs[i] + i * 1.9) * amps[i];
          ch.rotation.x = slack ? 0.55 : Math.cos(t * (freqs[i] * 0.7) + i) * (amps[i] * 0.5);
        }
      }
      if (parts.bubble_sweep_rings) {
        parts.bubble_sweep_rings.forEach((ring, i) => {
          const p = (t * (warning ? 1.8 : 0.65) + i * 0.33) % 1;
          const sc = 0.65 + p * (warning ? 1.65 : 0.85);
          ring.scale.set(sc, sc, 1);
          ring.material.opacity = warning ? (1 - p) * 0.75 : (1 - p) * 0.25;
        });
      }
      const armR = findBone(model, ['upperarm_r']);
      if (armR && restBones.has('upperarm_r')) {
        rotateBoneModelAxis(armR, restBones.get('upperarm_r').q, WORLD_X, missedGrip ? -0.95 : 0);
      }
      stateSnap.floatChainsWeighted = 3;
      stateSnap.slackNetDrift = slack;
      stateSnap.missedGrip = missedGrip;
    } else if (bossId === 'B03') {
      const buckles = inner.buckleHp ?? [100, 100];
      if (parts.rope_buckle_l) {
        parts.rope_buckle_l.visible = buckles[0] > 0;
        parts.rope_buckle_l.rotation.z = Math.sin(t * 2.4) * 0.15;
      }
      if (parts.rope_buckle_r) {
        parts.rope_buckle_r.visible = buckles[1] > 0;
        parts.rope_buckle_r.rotation.z = -Math.sin(t * 2.4) * 0.15;
      }
      if (parts.dragging_velvet_braid) {
        parts.dragging_velvet_braid.rotation.y = Math.sin(t * 2.0) * 0.22;
      }
      if (parts.plum_tail_l) parts.plum_tail_l.rotation.x = 0.16 + Math.sin(t * 2.6) * 0.12;
      if (parts.plum_tail_r) parts.plum_tail_r.rotation.x = 0.16 - Math.sin(t * 2.6) * 0.12;
      const surface = encState.caneSurface === 'tile' ? 'tile' : 'wood';
      stateSnap.caneTapSurface = surface;
      stateSnap.caneTapCue = spec.audioCues[surface];
      stateSnap.bucklesIntact = buckles.filter((hp) => hp > 0).length;
    } else if (bossId === 'B09') {
      // Pose rescuer hunched on all fours via model-space flexion (avoids mirrored roll glitches)
      const spine = findBone(model, ['spine_01']);
      const spine2 = findBone(model, ['spine_02']);
      const thighL = findBone(model, ['thigh_l']);
      const thighR = findBone(model, ['thigh_r']);
      const calfL = findBone(model, ['calf_l']);
      const calfR = findBone(model, ['calf_r']);
      const armL = findBone(model, ['upperarm_l']);
      const armR = findBone(model, ['upperarm_r']);
      rotateBoneModelAxis(spine, restBones.get('spine_01')?.q, WORLD_X, 0.92);
      rotateBoneModelAxis(spine2, restBones.get('spine_02')?.q, WORLD_X, 0.32);
      rotateBoneModelAxis(thighL, restBones.get('thigh_l')?.q, WORLD_X, -0.95);
      rotateBoneModelAxis(thighR, restBones.get('thigh_r')?.q, WORLD_X, -0.95);
      rotateBoneModelAxis(calfL, restBones.get('calf_l')?.q, WORLD_X, 1.05);
      rotateBoneModelAxis(calfR, restBones.get('calf_r')?.q, WORLD_X, 1.05);
      // Bare human palm rises forward before rush telegraph
      rotateBoneModelAxis(armL, restBones.get('upperarm_l')?.q, WORLD_X, warning ? -1.25 : -0.65);
      rotateBoneModelAxis(armR, restBones.get('upperarm_r')?.q, WORLD_X, -0.68);
      model.position.y = restModelY + 0.04;
      const clasps = inner.claspHp ?? [80, 80];
      if (parts.clasp_l) parts.clasp_l.visible = clasps[0] > 0;
      if (parts.clasp_r) parts.clasp_r.visible = clasps[1] > 0;
      if (parts.harness_pickup) parts.harness_pickup.visible = Boolean(resolution);
      if (parts.bare_human_palm) {
        parts.bare_human_palm.material.emissiveIntensity = warning ? 0.65 : 0.18;
      }
      stateSnap.onAllFours = true;
      stateSnap.barePalmRevealed = warning;
      stateSnap.claspsIntact = clasps.filter((hp) => hp > 0).length;
      stateSnap.harnessDropped = Boolean(resolution);
    } else if (bossId === 'B04') {
      const suspended = (inner.stuckTicks ?? 0) > 0 || Boolean(encState.suspended);
      const clanks = inner.clanks ?? 0;
      const swing = suspended ? Math.sin(t * 2.2) * 0.28 : 0;
      model.rotation.z = swing;
      if (parts.hanging_boot) parts.hanging_boot.rotation.z = -0.35 + Math.sin(t * 3.0) * 0.26;
      if (parts.overhead_line_anchor && parts.hoist_line_cable) {
        const top = parts.overhead_line_anchor.position;
        const spineAttach = new T.Vector3(Math.sin(swing) * 0.45, 1.55 + (suspended ? 0.22 : 0), 0);
        updateLinePoints(parts.hoist_line_cable, top, spineAttach, suspended ? 0.0 : 0.08);
      }
      if (parts.loose_chain_sweep) {
        parts.loose_chain_sweep.visible = clanks >= 2 || warning || Boolean(encState.looseChainPass);
        parts.loose_chain_sweep.rotation.z = t * 2.8;
      }
      stateSnap.independentLineAboveSpine = true;
      stateSnap.suspendedRecovery4s = suspended;
      stateSnap.stuckTicks = inner.stuckTicks ?? 0;
      stateSnap.looseChainActive = Boolean(parts.loose_chain_sweep?.visible);
    } else if (bossId === 'B05') {
      const valves = inner.valvesTurned ?? [false, false];
      const floats = inner.floatHp ?? [75, 75, 75];
      const activeLane = Math.floor(t * 0.55) % 3;
      const headYs = [1.41, 1.46, 1.62];
      const headSubmerged = [];
      const riseHeights = [];
      for (let i = 0; i < 3; i++) {
        const ripActive = warning ? i === activeLane : (encState.rippleLane ?? activeLane) === i || isContained;
        const rise = isContained ? 0.0 : ripActive ? 0.06 + 0.08 * Math.sin(t * (valves[0] ? 3.2 : 1.9) + i * 1.4) : -0.46;
        riseHeights.push(Number(rise.toFixed(3)));
        headSubmerged.push(!ripActive && !isContained);
        if (parts[`swimmer_cap_${i + 1}`]) {
          parts[`swimmer_cap_${i + 1}`].position.y = headYs[i] + rise;
        }
        if (parts[`lane_bib_${i + 1}`]) {
          parts[`lane_bib_${i + 1}`].position.y = (headYs[i] - 0.34) + rise;
          parts[`lane_bib_${i + 1}`].visible = floats[i] > 0;
        }
        if (parts.lane_ripples?.[i]) {
          parts.lane_ripples[i].material.opacity = ripActive ? 0.85 : 0.14;
          const sc = ripActive ? 0.85 + 0.28 * Math.sin(t * 5) : 0.65;
          parts.lane_ripples[i].scale.set(sc, sc, 1);
        }
      }
      if (parts.water_surface) {
        const drained = (valves[0] ? 1 : 0) + (valves[1] ? 1 : 0);
        parts.water_surface.position.y = 0.96 - drained * 0.3;
      }
      if (parts.lane_ropes) {
        parts.lane_ropes.forEach((rope) => {
          rope.position.y = isContained ? 0.36 : 0.99;
        });
      }
      stateSnap.swimmers = 3;
      stateSnap.headSubmerged = headSubmerged;
      stateSnap.riseHeights = riseHeights;
      stateSnap.laneRopesDropped = isContained;
    } else if (bossId === 'B06') {
      const bays = inner.baysCooled ?? [false, false];
      const cooledCount = (bays[0] ? 1 : 0) + (bays[1] ? 1 : 0);
      const rivetHp = inner.rivetHp ?? 260;
      // Independent swinging skirt plates
      if (parts.leather_skirt_plates) {
        parts.leather_skirt_plates.forEach((pl, i) => {
          pl.rotation.x = Math.sin(t * 2.3 + i * 1.1) * (warning ? 0.36 : 0.16);
        });
      }
      // Two bright rivet groups react to rivetHp
      const rivetGlow = rivetHp > 0 ? (warning ? 2.1 : 1.1) * (rivetHp / 260) : 0.05;
      if (parts.rivet_group_l) parts.rivet_group_l.material.emissiveIntensity = rivetGlow;
      if (parts.rivet_group_r) parts.rivet_group_r.material.emissiveIntensity = rivetGlow;
      // Dragging shoe limp
      if (parts.dragging_shoe) parts.dragging_shoe.position.z = 0.04 - Math.abs(Math.sin(t * 1.8)) * 0.08;
      // Cooled dark surface material swap after each coolant curtain
      const coolFactor = Math.min(1, cooledCount * 0.5 + (isContained ? 0.5 : 0));
      for (const hm of hotMaterials) {
        hm.mat.emissiveIntensity = hm.emissiveIntensity * (1 - coolFactor * 0.92);
        hm.mat.roughness = Math.min(0.95, hm.roughness + coolFactor * 0.45);
        hm.mat.color.copy(hm.color).lerp(new T.Color(0x232629), coolFactor * 0.78);
      }
      if (parts.cooling_floor_glow) {
        parts.cooling_floor_glow.material.opacity = Math.max(0.0, (warning ? 0.55 : 0.25) * (1 - coolFactor * 0.85));
      }
      stateSnap.cooledSurfaceRatio = coolFactor;
      stateSnap.skirtPlateCount = parts.leather_skirt_plates?.length ?? 0;
      stateSnap.rivetHp = rivetHp;
    } else if (bossId === 'B07') {
      const shackles = inner.shackleHp ?? [140, 140];
      const hooked = Boolean(isContained || inner.freightHooked || encState.captured);
      // Opposite limp cycles (phase inverted by PI!)
      const limpA = Math.sin(t * 2.1) * 0.06;
      const limpB = Math.sin(t * 2.1 + Math.PI) * 0.06;
      if (parts.coat_long_l) parts.coat_long_l.position.y = 0.72 + limpA;
      if (parts.coat_short_r) parts.coat_short_r.position.y = 0.98 + limpB;
      if (parts.waist_shackle_l) {
        parts.waist_shackle_l.position.y = 0.88 + limpA;
        parts.waist_shackle_l.visible = shackles[0] > 0;
      }
      if (parts.waist_shackle_r) {
        parts.waist_shackle_r.position.y = 0.88 + limpB;
        parts.waist_shackle_r.visible = shackles[1] > 0;
      }
      const pL = parts.waist_shackle_l?.position ?? new T.Vector3(-0.34, 0.88, 0.06);
      const pR = parts.waist_shackle_r?.position ?? new T.Vector3(0.34, 0.88, -0.06);
      const midPin = hooked ? new T.Vector3(0, 1.86, 0.0) : null;
      if (parts.deforming_safety_line) {
        const sag = inner.cableSlack ? 0.34 : 0.02;
        updateLinePoints(parts.deforming_safety_line, pL, pR, sag, midPin);
      }
      if (parts.midpoint_node) {
        parts.midpoint_node.position.copy(midPin ?? new T.Vector3(0, 0.88 - (inner.cableSlack ? 0.34 : 0.02), 0.0));
      }
      if (parts.capture_hook_pin) parts.capture_hook_pin.visible = hooked;
      stateSnap.oppositeLimpOffset = Number((limpA - limpB).toFixed(4));
      stateSnap.midpointHookedAtCapture = hooked;
      stateSnap.shacklesIntact = shackles.filter((hp) => hp > 0).length;
    } else if (bossId === 'B08') {
      const groupsAcross = inner.groupsAcross ?? 0;
      const shuttersPassed = inner.shuttersPassed ?? 0;
      const liveHornCut = Boolean(inner.liveHornCut);
      const needleFalling = Boolean(inner.needleFalling || warning);
      // Animate 12 instanced crowd silhouettes (3 groups of 4)
      if (parts.crowd_instances) {
        for (let idx = 0; idx < 12; idx++) {
          const grp = Math.floor(idx / 4);
          const col = idx % 4;
          const across = grp < groupsAcross || isContained;
          const x = -2.4 + col * 0.48 + (across ? 3.8 : 0);
          const z = 1.85 + grp * 0.62;
          tempObj.position.set(x, 0.62 + Math.abs(Math.sin(t * 2.4 + idx)) * 0.05, z);
          tempObj.rotation.set(0, Math.PI, 0);
          tempObj.scale.setScalar(1);
          tempObj.updateMatrix();
          parts.crowd_instances.setMatrixAt(idx, tempObj.matrix);
        }
        parts.crowd_instances.instanceMatrix.needsUpdate = true;
      }
      // Sync chain tension & alternating white acoustic bars
      const pulse = Math.sin(t * (needleFalling ? 9.0 : 3.2));
      if (parts.white_bars) {
        parts.white_bars.forEach((bar, i) => {
          const on = !liveHornCut && ((i % 2 === 0) ? pulse >= 0 : pulse < 0);
          bar.material.emissiveIntensity = on ? 1.5 : 0.12;
          bar.material.opacity = on ? 0.98 : 0.25;
        });
      }
      if (parts.tension_chain) {
        updateLinePoints(
          parts.tension_chain,
          new T.Vector3(-1.85, 2.55, 1.05),
          new T.Vector3(1.85, 2.55, 1.05),
          liveHornCut ? 0.48 : 0.06 + Math.max(0, pulse) * 0.08
        );
      }
      // Split horn cone vibration
      if (parts.cone_l && parts.cone_r) {
        const vib = liveHornCut ? 0.0 : Math.abs(pulse) * 0.08;
        parts.cone_l.position.x = -0.06 - vib;
        parts.cone_r.position.x = 0.06 + vib;
      }
      // Red needle drop
      if (parts.gauge_needle) {
        parts.gauge_needle.rotation.z = needleFalling ? -1.15 : liveHornCut ? -1.4 : -0.25 + pulse * 0.25;
      }
      // Closing blast shutters
      const shutterClose = Math.min(1, shuttersPassed * 0.42 + (warning ? 0.15 : 0));
      if (parts.blast_shutters) {
        parts.blast_shutters[0].position.x = -1.45 + shutterClose * 0.95;
        parts.blast_shutters[1].position.x = 1.45 - shutterClose * 0.95;
      }
      // Loose tape flutter & feed plug pop
      if (parts.loose_tape_strip) parts.loose_tape_strip.rotation.z = Math.sin(t * 4.2) * 0.24;
      if (parts.feed_plug) {
        parts.feed_plug.position.z = liveHornCut ? 1.42 : 0.96;
        parts.feed_plug.position.y = liveHornCut ? 1.65 : 1.95;
      }
      stateSnap.liveHornCut = liveHornCut;
      stateSnap.liveHornMouthVisibleFromHighPath = true;
      stateSnap.groupsAcross = groupsAcross;
      stateSnap.shuttersPassed = shuttersPassed;
      stateSnap.tensionBarsSynced = !liveHornCut;
    }

    lastState = stateSnap;
    model.userData.bossPerf = stateSnap;
    return stateSnap;
  }

  function inspect() {
    return {
      ...lastState,
      spec,
      attachedPartNames: Object.keys(parts),
      missingRequiredParts: spec.requiredParts.filter((req) => {
        if (req === 'red_rect_stamps') return !parts.red_rect_stamps?.length;
        if (req === 'bubble_sweep_rings') return !parts.bubble_sweep_rings?.length;
        if (req === 'lane_ropes') return !parts.lane_ropes?.length;
        if (req === 'lane_ripples') return !parts.lane_ripples?.length;
        if (req === 'leather_skirt_plates') return !parts.leather_skirt_plates?.length;
        if (req === 'blast_shutters') return !parts.blast_shutters?.length;
        if (req === 'white_bars') return !parts.white_bars?.length;
        return !parts[req];
      }),
    };
  }

  function dispose() {
    const { geos, mats, texs } = collectDisposables(model);
    for (const obj of added) obj.parent?.remove(obj);
    geos.forEach((g) => g.dispose());
    mats.forEach((m) => m.dispose());
    texs.forEach((tx) => tx.dispose());
    for (const hm of hotMaterials) {
      hm.mat.color.copy(hm.color);
      hm.mat.emissive.copy(hm.emissive);
      hm.mat.emissiveIntensity = hm.emissiveIntensity;
      hm.mat.roughness = hm.roughness;
    }
    delete model.userData.bossPerf;
  }

  update(0, {});
  return { spec, parts, update, inspect, dispose };
}
