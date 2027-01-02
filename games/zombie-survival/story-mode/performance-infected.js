import * as T from 'three';

// Live performance specifications for all 10 infected archetypes (INF01–INF10).
// Matches games/zombie-survival/story-mode/plan/Second-Bell-Field-Inventory.md verbatim.
export const INFECTED_PERFORMANCE_SPECS = Object.freeze({
  Walker: {
    id: 'INF01', glb: 'p5_inf01_walker.glb', tell: 'reach',
    brief: 'loose right sole flaps at toe. Drag a crescent in wet grit and reach with the opposite hand.',
    glbMeshes: [],
    props: ['loose_sole_r', 'grit_crescent'],
  },
  Runner: {
    id: 'INF02', glb: 'p5_inf02_runner.glb', tell: 'plant',
    brief: 'split red windbreaker exposes pale lining. Two unequal landings then planted heel. Fold over a missed tackle.',
    glbMeshes: [],
    props: ['split_windbreaker_l', 'split_windbreaker_r', 'pale_lining'],
  },
  Breaker: {
    id: 'INF03', glb: 'p5_inf03_breaker.glb', tell: 'test',
    brief: 'plaster ridges on both arms, broken pencil lodged in wrap. Test with wrists, commit with shoulder, recoil from empty frame.',
    glbMeshes: ['INF03_Breaker_Plaster_L_LOD0', 'INF03_Breaker_Plaster_R_LOD0'],
    props: ['broken_pencil_wrap'],
  },
  Brute: {
    id: 'INF04', glb: 'p5_inf04_brute.glb', tell: 'shoulder',
    brief: 'rust vest with open back straps. Scuff heel, rotate weight visibly and drop one knee after impact.',
    glbMeshes: ['INF04_Brute_ChestPlate', 'INF04_Brute_Greave_L', 'INF04_Brute_Greave_R', 'INF04_Brute_Pauldron_L', 'INF04_Brute_Pauldron_R'],
    props: ['rust_vest_strap_l', 'rust_vest_strap_r'],
  },
  Wader: {
    id: 'INF05', glb: 'p5_inf05_wader.glb', tell: 'breach',
    brief: 'hem floats on three bones with stained tide seam. Bubbles lead head. Lift dripping sleeve first, drag hand down on miss.',
    glbMeshes: [],
    props: ['hem_bone_1', 'hem_bone_2', 'hem_bone_3', 'lead_bubbles'],
  },
  Listener: {
    id: 'INF06', glb: 'p5_inf06_listener.glb', tell: 'click',
    brief: 'bare heels, torn hearing protectors at neck. Tilt ear toward impact, click jaw twice and overshoot into wall.',
    glbMeshes: [],
    props: ['torn_ear_protector_l', 'torn_ear_protector_r'],
  },
  Sleeper: {
    id: 'INF07', glb: 'p5_inf07_sleeper.glb', tell: 'rise',
    brief: 'accordion collar breathes under chalk. Raise sternum, unfold elbows then plant feet. Distinguish from harmless bodies.',
    glbMeshes: ['INF07_Sleeper_BreathingCollar'],
    props: ['chalk_collar_dust'],
  },
  Clinger: {
    id: 'INF08', glb: 'p5_inf08_clinger.glb', tell: 'grip',
    brief: 'orange safety buckle, chalky fingers. Open one hand to release grit, widen shadow and drop into bent knees.',
    glbMeshes: ['INF08_Clinger_ChestHarness', 'INF08_Clinger_HarnessBelt'],
    props: ['orange_safety_buckle', 'chalk_fingers_l', 'chalk_fingers_r', 'drop_shadow_disc'],
  },
  BellCarrier: {
    id: 'INF09', glb: 'p5_inf09_bellcarrier.glb', tell: 'shake',
    brief: 'chime strap with independent brass strips. Pull taut before shake. Switch to quiet broken strap after severing.',
    glbMeshes: ['INF09_BellCarrier_BellChains'],
    props: ['chime_strip_1', 'chime_strip_2', 'chime_strip_3', 'chime_strip_4', 'broken_quiet_strap'],
  },
  Shadow: {
    id: 'INF10', glb: 'p5_inf10_shadow.glb', tell: 'lunge',
    brief: 'reflective patch and matte split coat. Shift between pools of light in a crouch. Show both elbows before spring.',
    glbMeshes: ['INF10_Shadow_EyePatch'],
    props: ['reflective_patch', 'matte_split_coat_l', 'matte_split_coat_r'],
  },
});

const KINDS = Object.keys(INFECTED_PERFORMANCE_SPECS);

export function detectInfectedKind(model, index = 0) {
  let found = null;
  model.traverse((o) => {
    if (found) return;
    const match = o.name.match(/INF(0[1-9]|10)_([A-Za-z]+)/);
    if (match) {
      const idx = Number(match[1]) - 1;
      if (KINDS[idx]) found = KINDS[idx];
    }
  });
  return found ?? KINDS[index % KINDS.length] ?? 'Walker';
}

function makeMesh(name, geometry, color, opts = {}) {
  const mat = new T.MeshStandardMaterial({
    color,
    roughness: opts.roughness ?? 0.72,
    metalness: opts.metalness ?? 0.0,
    emissive: opts.emissive ?? 0x000000,
    emissiveIntensity: opts.emissiveIntensity ?? 0,
    transparent: opts.transparent ?? false,
    opacity: opts.opacity ?? 1,
    side: opts.doubleSided ? T.DoubleSide : T.FrontSide,
  });
  const mesh = new T.Mesh(geometry, mat);
  mesh.name = `infperf_${name}`;
  if (opts.pos) mesh.position.set(...opts.pos);
  if (opts.rot) mesh.rotation.set(...opts.rot);
  return mesh;
}

export function bindInfectedPerformance(model, kindOverride = null, index = 0) {
  const kind = kindOverride && INFECTED_PERFORMANCE_SPECS[kindOverride] ? kindOverride : detectInfectedKind(model, index);
  const spec = INFECTED_PERFORMANCE_SPECS[kind];
  const parts = {};
  const hemBones = [];
  const chimeStrips = [];

  const attach = (name, boneName, geo, color, opts = {}) => {
    const mesh = makeMesh(`${spec.id}_${name}`, geo, color, { ...opts, pos: null, rot: null });
    model.updateMatrixWorld(true);
    const bone = model.getObjectByName(boneName);
    const anchor = bone ? bone.getWorldPosition(new T.Vector3()) : new T.Vector3();
    const rootPos = model.getWorldPosition(new T.Vector3());
    const rel = opts.pos ?? [0, 0, 0];
    mesh.position.set(anchor.x - rootPos.x + rel[0], anchor.y - rootPos.y + rel[1], anchor.z - rootPos.z + rel[2]);
    if (opts.rot) mesh.rotation.set(...opts.rot);
    model.add(mesh);
    model.updateMatrixWorld(true);
    if (bone) bone.attach(mesh);
    parts[name] = mesh;
    return mesh;
  };

  switch (kind) {
    case 'Walker':
      attach('loose_sole_r', 'ball_r', new T.BoxGeometry(0.09, 0.014, 0.14), 0x2a2520, { pos: [0, -0.02, 0.04], roughness: 0.9 });
      attach('grit_crescent', 'Root', new T.TorusGeometry(0.24, 0.012, 6, 16, Math.PI * 0.75), 0x5c5347, { pos: [0.04, -0.012, 0.02], rot: [Math.PI / 2, 0, -0.3], transparent: true, opacity: 0.55 });
      break;
    case 'Runner':
      attach('split_windbreaker_l', 'spine_02', new T.BoxGeometry(0.11, 0.34, 0.014), 0xb82925, { pos: [-0.09, 0.14, 0.125], rot: [0, -0.25, 0], roughness: 0.42 });
      attach('split_windbreaker_r', 'spine_02', new T.BoxGeometry(0.11, 0.34, 0.014), 0xb82925, { pos: [0.09, 0.14, 0.125], rot: [0, 0.25, 0], roughness: 0.42 });
      attach('pale_lining', 'spine_02', new T.BoxGeometry(0.14, 0.3, 0.008), 0xdad5c7, { pos: [0, 0.14, 0.12], roughness: 0.7 });
      break;
    case 'Breaker':
      attach('broken_pencil_wrap', 'lowerarm_r', new T.CylinderGeometry(0.006, 0.005, 0.095, 6), 0xd9b040, { pos: [-0.04, -0.03, 0.06], rot: [0.35, 0, -0.45], roughness: 0.65 });
      break;
    case 'Brute':
      attach('rust_vest_strap_l', 'spine_02', new T.BoxGeometry(0.028, 0.28, 0.012), 0x80422b, { pos: [-0.08, 0.12, -0.155], rot: [0.18, 0, 0.08], roughness: 0.85 });
      attach('rust_vest_strap_r', 'spine_02', new T.BoxGeometry(0.028, 0.28, 0.012), 0x80422b, { pos: [0.08, 0.12, -0.155], rot: [0.22, 0, -0.1], roughness: 0.85 });
      break;
    case 'Wader': {
      // 3-bone articulated floating hem chain with stained tide seam (model-space vertical!)
      model.updateMatrixWorld(true);
      const pelvis = model.getObjectByName('pelvis');
      const rootPos = model.getWorldPosition(new T.Vector3());
      const anchor = pelvis ? pelvis.getWorldPosition(new T.Vector3()) : new T.Vector3(0, 0.9, 0);
      let parent = null;
      for (let i = 1; i <= 3; i++) {
        const bone = new T.Group();
        bone.name = `hem_bone_${i}`;
        if (!parent) {
          bone.position.set(anchor.x - rootPos.x, anchor.y - rootPos.y - 0.12, anchor.z - rootPos.z);
          model.add(bone);
          model.updateMatrixWorld(true);
          if (pelvis) pelvis.attach(bone);
        } else {
          bone.position.set(0, -0.13, 0);
          parent.add(bone);
        }
        const strip = makeMesh(`${spec.id}_hem_${i}`, new T.CylinderGeometry(0.18 + i * 0.01, 0.19 + i * 0.014, 0.12, 12, 1, true), i === 3 ? 0x3b4d47 : 0x5d6658, { pos: [0, -0.05, 0], roughness: i === 3 ? 0.28 : 0.72, doubleSided: true });
        bone.add(strip);
        parts[`hem_bone_${i}`] = bone;
        hemBones.push(bone);
        parent = bone;
      }
      attach('lead_bubbles', 'head', new T.SphereGeometry(0.028, 8, 6), 0xbcd8e0, { pos: [0, 0.22, 0.12], transparent: true, opacity: 0.65, roughness: 0.15 });
      break;
    }
    case 'Listener':
      attach('torn_ear_protector_l', 'neck_01', new T.CylinderGeometry(0.036, 0.036, 0.026, 10), 0x3b3d3f, { pos: [-0.072, -0.01, 0.035], rot: [0, 0, Math.PI / 2], roughness: 0.75 });
      attach('torn_ear_protector_r', 'neck_01', new T.CylinderGeometry(0.036, 0.036, 0.026, 10), 0x3b3d3f, { pos: [0.072, -0.01, 0.035], rot: [0, 0, Math.PI / 2], roughness: 0.75 });
      break;
    case 'Sleeper':
      attach('chalk_collar_dust', 'neck_01', new T.TorusGeometry(0.088, 0.014, 6, 16), 0xdad8cf, { pos: [0, 0.01, 0.015], rot: [Math.PI / 2, 0, 0], roughness: 0.96 });
      break;
    case 'Clinger':
      attach('orange_safety_buckle', 'spine_03', new T.BoxGeometry(0.058, 0.044, 0.022), 0xe66a1c, { pos: [0, 0.12, 0.135], roughness: 0.38 });
      attach('chalk_fingers_l', 'hand_l', new T.SphereGeometry(0.028, 8, 6), 0xdad7ce, { pos: [0.01, -0.02, 0.01], roughness: 0.96 });
      attach('chalk_fingers_r', 'hand_r', new T.SphereGeometry(0.028, 8, 6), 0xdad7ce, { pos: [-0.01, -0.02, 0.01], roughness: 0.96 });
      attach('drop_shadow_disc', 'Root', new T.CircleGeometry(0.36, 18), 0x0b0d0e, { pos: [0, -0.01, 0], rot: [-Math.PI / 2, 0, 0], transparent: true, opacity: 0.48, doubleSided: true });
      break;
    case 'BellCarrier': {
      for (let i = 1; i <= 4; i++) {
        const strip = attach(
          `chime_strip_${i}`,
          'spine_03',
          new T.BoxGeometry(0.014, 0.13, 0.008),
          0xc9a043,
          { pos: [-0.075 + (i - 1) * 0.05, 0.16, 0.14], metalness: 0.88, roughness: 0.25 },
        );
        chimeStrips.push(strip);
      }
      const broken = attach('broken_quiet_strap', 'spine_03', new T.BoxGeometry(0.18, 0.016, 0.01), 0x453b31, { pos: [0, 0.14, 0.14], rot: [0, 0, -0.35], roughness: 0.85 });
      broken.visible = false;
      break;
    }
    case 'Shadow':
      attach('reflective_patch', 'spine_02', new T.BoxGeometry(0.09, 0.055, 0.008), 0xdce6ed, { pos: [0, 0.2, 0.125], metalness: 0.65, roughness: 0.2, emissive: 0x6c808f, emissiveIntensity: 0.35 });
      attach('matte_split_coat_l', 'pelvis', new T.BoxGeometry(0.14, 0.44, 0.014), 0x16191c, { pos: [-0.1, -0.22, -0.1], rot: [0.08, -0.18, 0], roughness: 0.98 });
      attach('matte_split_coat_r', 'pelvis', new T.BoxGeometry(0.14, 0.44, 0.014), 0x16191c, { pos: [0.1, -0.22, -0.1], rot: [0.08, 0.18, 0], roughness: 0.98 });
      break;
    default:
      break;
  }

  const state = {
    id: spec.id,
    kind,
    tell: spec.tell,
    brief: spec.brief,
    parts,
    hemBones,
    chimeStrips,
    phaseState: 'idle',
    severed: false,
    shadowScale: 1,
    clock: 0,
  };
  model.userData.infectedPerf = {
    id: state.id,
    kind: state.kind,
    tell: state.tell,
    attachedProps: Object.keys(parts),
    phaseState: state.phaseState,
    severed: state.severed,
  };
  return state;
}

export function applyInfectedPerformance(c, w, dt) {
  const st = c.perf ?? (c.perf = bindInfectedPerformance(c.m, w.kind));
  st.clock += Math.max(0, dt);
  const t = st.clock;
  const phase = t * Math.PI * 2;
  const spine = c.m.getObjectByName('spine_02');
  const head = c.m.getObjectByName('head');
  const upperL = c.m.getObjectByName('upperarm_l');
  const upperR = c.m.getObjectByName('upperarm_r');
  const lowerL = c.m.getObjectByName('lowerarm_l');
  const lowerR = c.m.getObjectByName('lowerarm_r');
  const thighL = c.m.getObjectByName('thigh_l');
  const calfL = c.m.getObjectByName('calf_l');

  st.phaseState = w.hp <= 0 ? 'dead' : w.windup ? `tell_${w.tell ?? st.tell}` : w.last === 'miss' ? 'miss_recovery' : w.pose?.toLowerCase?.() ?? 'idle';

  const rotateModelAxis = (bone, worldAxis, angle) => {
    if (!bone || !angle) return;
    c.m.updateMatrixWorld(true);
    const parentQ = bone.parent ? bone.parent.getWorldQuaternion(new T.Quaternion()) : new T.Quaternion();
    const localAxis = worldAxis.clone().applyQuaternion(parentQ.invert()).normalize();
    bone.quaternion.premultiply(new T.Quaternion().setFromAxisAngle(localAxis, angle));
  };
  const axisX = new T.Vector3(1, 0, 0);

  switch (st.kind) {
    case 'Walker': {
      // Flap loose right sole and drag grit crescent during walk
      if (st.parts.loose_sole_r) {
        st.parts.loose_sole_r.rotation.x = w.pose === 'Walk' ? Math.max(0, Math.sin(phase * 1.4)) * 0.55 : 0.08;
      }
      if (st.parts.grit_crescent) {
        st.parts.grit_crescent.visible = w.pose === 'Walk' || !!w.windup;
      }
      if (w.windup && upperL) upperL.rotation.x -= 0.45;
      break;
    }
    case 'Runner': {
      if (st.parts.split_windbreaker_l && st.parts.split_windbreaker_r) {
        const splay = w.pose === 'Run' ? 0.45 : 0.25;
        st.parts.split_windbreaker_l.rotation.y = -splay;
        st.parts.split_windbreaker_r.rotation.y = splay;
      }
      if (w.last === 'miss' && spine) spine.rotation.x += 0.48;
      break;
    }
    case 'Breaker': {
      if (w.windup) {
        if ((w.tests ?? 0) < 2) {
          if (lowerL) lowerL.rotation.x -= 0.35 * Math.sin(phase * 2.2);
          if (lowerR) lowerR.rotation.x -= 0.35 * Math.sin(phase * 2.2);
        } else if (spine) {
          spine.rotation.x += 0.32;
        }
      } else if (w.last === 'miss' && spine) {
        spine.rotation.x -= 0.28;
      }
      break;
    }
    case 'Brute': {
      if (st.parts.rust_vest_strap_l && st.parts.rust_vest_strap_r) {
        const sway = Math.sin(phase * 0.8) * 0.14;
        st.parts.rust_vest_strap_l.rotation.x = 0.2 + sway;
        st.parts.rust_vest_strap_r.rotation.x = 0.22 - sway;
      }
      if ((w.last === 'contact' || w.stun > 0) && thighL && calfL) {
        st.phaseState = 'one_knee_drop';
        const pelvis = c.m.getObjectByName('pelvis');
        if (pelvis) {
          c.m.updateMatrixWorld(true);
          const wp = pelvis.getWorldPosition(new T.Vector3());
          wp.y -= 0.28;
          pelvis.position.copy(pelvis.parent.worldToLocal(wp));
        }
        rotateModelAxis(thighL, axisX, -0.78);
        rotateModelAxis(calfL, axisX, 1.38);
      }
      break;
    }
    case 'Wader': {
      // Float 3-bone hem with progressive phase lag
      st.hemBones.forEach((b, i) => {
        b.rotation.x = Math.sin(phase * 0.75 - i * 0.8) * (0.09 + i * 0.05);
        b.rotation.z = Math.cos(phase * 0.6 - i * 0.7) * (0.06 + i * 0.04);
      });
      if (st.parts.lead_bubbles) st.parts.lead_bubbles.position.y = 0.22 + 0.04 * Math.sin(phase * 1.6);
      if (w.windup && upperL) upperL.rotation.x -= 0.58;
      if (w.last === 'miss' && upperR) upperR.rotation.x += 0.42;
      break;
    }
    case 'Listener': {
      if (w.heard || w.windup) {
        if (head) head.rotation.z = 0.32 * Math.sin(w.clicks ? phase * 3.0 : 1);
      }
      if (w.last === 'miss' && spine) spine.rotation.x += 0.35;
      break;
    }
    case 'Sleeper': {
      const collar = c.m.getObjectByName('INF07_Sleeper_BreathingCollar');
      const breath = 1 + 0.075 * Math.sin(phase * 0.55);
      if (collar) collar.scale.set(breath, 1, breath);
      if (!w.awake) {
        st.phaseState = w.windup ? 'wake_sequence' : 'dormant_breathing';
        if (w.windup) {
          // Raise sternum -> unfold elbows -> plant feet
          const frac = 1 - Math.max(0, Math.min(1, w.windup / 108));
          if (spine) spine.rotation.x -= 0.28 * frac;
          if (frac > 0.33 && lowerL && lowerR) {
            lowerL.rotation.x += 0.35 * ((frac - 0.33) / 0.67);
            lowerR.rotation.x += 0.35 * ((frac - 0.33) / 0.67);
          }
        } else if (spine) {
          spine.rotation.x += 0.42;
        }
      }
      break;
    }
    case 'Clinger': {
      const widen = w.tell === 'shadow' ? 1.85 : w.windup ? 1.35 : 1.0;
      st.shadowScale = widen;
      if (st.parts.drop_shadow_disc) st.parts.drop_shadow_disc.scale.set(widen, widen, 1);
      if (w.grounded && thighL) {
        st.phaseState = 'bent_knee_drop';
        thighL.rotation.x -= 0.42;
      }
      break;
    }
    case 'BellCarrier': {
      const severed = !!w.disabled;
      st.severed = severed;
      st.chimeStrips.forEach((strip, idx) => {
        strip.visible = !severed;
        if (!severed) {
          strip.rotation.z = w.windup ? Math.sin(phase * 5.0 + idx) * 0.35 : Math.sin(phase * 0.9 + idx) * 0.08;
        }
      });
      if (st.parts.broken_quiet_strap) st.parts.broken_quiet_strap.visible = severed;
      if (severed) st.phaseState = 'quiet_broken_strap';
      break;
    }
    case 'Shadow': {
      if (spine && !w.windup) spine.rotation.x += 0.26; // crouched pool shift
      if (w.windup) {
        st.phaseState = 'elbows_before_spring';
        if (upperL) upperL.rotation.z += 0.45;
        if (upperR) upperR.rotation.z -= 0.45;
      }
      break;
    }
    default:
      break;
  }

  c.m.userData.infectedPerf = {
    id: st.id,
    kind: st.kind,
    tell: st.tell,
    attachedProps: Object.keys(st.parts),
    phaseState: st.phaseState,
    severed: st.severed,
    shadowScale: st.shadowScale,
  };
  return st;
}
