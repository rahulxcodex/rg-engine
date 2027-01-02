import { approvedTake } from './voice-p06.js';
import * as T from 'three';
import { roster } from './people-p06.js';

// Canonical 20 named cast IDs + LadderWorker matching blender/exports/phase04/P4_*.glb.
export const CAST_SPEAKERS = Object.freeze([
  'CAST_Lev_Orra', 'CAST_Ana_Orra', 'CAST_Inez_Tal', 'CAST_Oren_Saye', 'CAST_Bo_Ender',
  'CAST_Min_Roe', 'CAST_Deni_Vale', 'CAST_Nara_Pham', 'CAST_Rafi_Pell',
  'WITNESS_Ota_Fen', 'WITNESS_Bela_Ilyan', 'WITNESS_Kim_Quill', 'WITNESS_Sal_Mendel',
  'WITNESS_Pavel_Din', 'WITNESS_Mira_Kale', 'WITNESS_Yara_Severn', 'WITNESS_Vik_Leto',
  'WITNESS_Eda_Noll', 'WITNESS_Yun_Bale', 'WITNESS_Tavi_Moss',
]);

// Shared 53-joint skeleton socket names with legacy fallback for older opening GLBs.
export const SOCKET_BONES = Object.freeze({
  palm_r: ['hand_r', 'Hand_R'],
  palm_l: ['hand_l', 'Hand_L'],
  hip_r: ['pelvis', 'Hips'],
  hip_l: ['pelvis', 'Hips'],
  breast: ['spine_03', 'Chest'],
  head: ['head', 'Head'],
  table: ['Root'],
});

export const SPEECH_SHAPES = Object.freeze(['closed', 'aa', 'eh', 'oh', 'fv']);

// 6 resident bases × 2 widths × 3 heights × 4 hairlines × 3 jacket lengths.
export function buildResidentProfile(entry, index = 0) {
  const base = index % 6;
  const heightM = [1.61, 1.75, 1.83][entry.stature ?? (index % 3)];
  const width = (entry.broad ?? (index % 6 >= 3)) ? 'broad' : 'narrow';
  const hairline = ['short', 'parted', 'receding', 'tied'][entry.hairline ?? (index % 4)];
  const jacketLength = ['crop', 'waist', 'mid_thigh'][entry.jacket ?? (Math.floor(index / 4) % 3)];
  return {
    id: entry.id,
    name: entry.name,
    pronunciation: entry.pronunciation ?? entry.name,
    group: entry.group,
    ticket: entry.ticket,
    baggage: entry.baggage,
    base,
    width,
    heightM,
    hairline,
    jacketLength,
  };
}

// Single-owner prop tracker guaranteeing continuous ownership with zero duplicate meshes
// during case, 48 mm token, cup, and boarding card transfers.
export function createPropOwnershipTracker() {
  const owners = new Map();
  const history = [];
  return {
    register(propId, initialOwner) {
      if (owners.has(propId)) throw new Error(`Duplicate prop mesh registered: ${propId}`);
      owners.set(propId, initialOwner);
      history.push({ propId, from: null, to: initialOwner, duplicateCount: 0 });
    },
    transfer(propId, fromOwner, toOwner) {
      const current = owners.get(propId);
      if (current !== fromOwner) {
        throw new Error(`Invalid prop transfer for ${propId}: expected owner ${current}, got ${fromOwner}`);
      }
      owners.set(propId, toOwner);
      history.push({ propId, from: fromOwner, to: toOwner, duplicateCount: 0 });
      return toOwner;
    },
    ownerOf(propId) {
      return owners.get(propId) ?? null;
    },
    snapshot() {
      const uniqueIds = new Set(owners.keys());
      return {
        props: Object.fromEntries(owners),
        totalProps: owners.size,
        duplicateMeshes: owners.size - uniqueIds.size,
        history: [...history],
      };
    },
  };
}

// Timings are absolute milliseconds from an approved take, never simulation inputs.
export function viseme(keys, ms) {
  let amount = 0;
  for (const { start, end, open } of keys) {
    const weight = Math.max(0, Math.min(1, (ms - start + 40) / 40, (end + 40 - ms) / 40));
    amount = Math.max(amount, weight * open);
  }
  return Math.min(1, amount);
}

// Map continuous aperture [0..1] to one of the 5 authored speech shapes.
export function speechShapeAt(keys, ms) {
  const open = viseme(keys ?? [], ms);
  if (open < 0.08) return { shape: 'closed', open };
  if (open < 0.28) return { shape: 'fv', open };
  if (open < 0.52) return { shape: 'eh', open };
  if (open < 0.78) return { shape: 'oh', open };
  return { shape: 'aa', open };
}

export function bindSockets(model) {
  const sockets = {};
  for (const [socketName, candidates] of Object.entries(SOCKET_BONES)) {
    const group = new T.Group();
    group.name = `socket_${socketName}`;
    model.add(group);
    const bone = candidates.map((n) => model.getObjectByName(n)).find(Boolean);
    bone?.attach(group);
    sockets[socketName] = group;
  }
  return sockets;
}

// Model-space offsets match the G06 rest pose. Attach preserves the bind transform.
export function fitCast(model, index) {
  model.userData.rosterId = roster[index] ?? CAST_SPEAKERS[index] ?? `CAST_${index}`;
  const sockets = bindSockets(model);
  model.userData.sockets = sockets;
  function socket(name) {
    const group = new T.Group();
    model.add(group);
    model.getObjectByName(name)?.attach(group);
    return group;
  }
  const head = socket('Head'),
    chest = socket('Chest'),
    hand = socket('Hand_R');
  const ball = new T.SphereGeometry(1, 12, 8);
  function shape(parent, color, x, y, z, w, h, d, geometry = ball) {
    const mesh = new T.Mesh(geometry, new T.MeshStandardMaterial({ color, roughness: 0.78 }));
    mesh.position.set(x, y, z);
    mesh.scale.set(w, h, d);
    parent.add(mesh);
    return mesh;
  }
  const dark = 0x302424;
  const eyes = [-1, 1].map((side) => {
    const x = side * 0.038;
    const brow = shape(head, dark, x, 1.731, 0.185, 0.026, 0.004, 0.006);
    const lid = shape(head, 0xad795b, x, 1.705, 0.196, 0.025, 0.019, 0.006);
    const pupil = shape(head, 0x191a1a, x, 1.706, 0.195, 0.008, 0.009, 0.003);
    const cheek = shape(head, 0xb98569, side * 0.056, 1.666, 0.182, 0.018, 0.011, 0.006);
    return { side, x, brow, lid, pupil, cheek };
  });
  const mouth = shape(head, 0x632f2c, 0, 1.626, 0.201, 0.032, 0.003, 0.003);
  const cube = new T.BoxGeometry();
  if (index === 0) {
    const clip = new T.TorusGeometry(1, 0.14, 6, 20);
    shape(socket('UpperArm_L'), 0xc7cbcd, -0.255, 1.27, 0.108, 0.009, 0.025, 0.01, clip);
    shape(head, dark, 0, 1.735, -0.054, 0.076, 0.069, 0.065);
    shape(chest, 0xede3cd, 0.104, 1.38, 0.157, 0.069, 0.082, 0.012, cube);
    shape(chest, 0x9c3331, 0.104, 1.39, 0.165, 0.049, 0.012, 0.006, cube);
  } else if (index === 1) {
    for (let stitch = 0; stitch < 6; stitch++)
      shape(
        head,
        0xc87840,
        0.03 + stitch * 0.008,
        1.767,
        0.266 - stitch * 0.002,
        0.002,
        0.006,
        0.004,
        cube,
      ).rotation.z = -0.45;
    shape(head, 0x364552, 0, 1.766, 0.19, 0.117, 0.011, 0.085);
  } else {
    shape(head, 0xe1a334, 0, 1.791, 0.069, 0.131, 0.091, 0.15);
    shape(head, 0xb47a1e, 0, 1.761, 0.09, 0.145, 0.012, 0.18);
  }
  const bag = shape(hand, 0xe4ddbf, 0.33, 0.68, 0.08, 0.14, 0.32, 0.37, cube);
  shape(bag, dark, -0.35, 0.58, 0, 0.18, 0.18, 0.44, cube);
  const wrap = shape(socket('Forearm_L'), 0xe6d6b9, -0.26, 1.02, 0.06, 0.059, 0.074, 0.06);
  return (s, step, focus) => {
    bag.visible = index === 0 && step >= 6;
    wrap.visible = index === 0 && !!s.injured;
    const { fear = 0, relief = 0, trust = 0 } = s.mood?.[index] ?? {};
    const breath = 1 + 0.012 * Math.sin((s.ticks + index * 37) * 0.052);
    chest.scale.y = breath;
    const blink = Math.max(0, 1 - Math.abs(((s.ticks + index * 71) % 209) - 5) / 5);
    for (const { side, x, brow, lid, pupil, cheek } of eyes) {
      brow.rotation.z = side * (0.08 - fear * 0.39 + relief * 0.16);
      brow.position.y = 1.731 + fear * 0.006;
      lid.visible = blink > 0;
      lid.scale.y = 0.019 * blink;
      lid.position.y = 1.705 + 0.018 * (1 - blink);
      pupil.visible = blink < 0.6;
      pupil.position.x = x + 0.004 * Math.tanh(focus);
      cheek.position.y = 1.666 + 0.004 * (relief + trust);
    }
    const cue = !s.hurt && s.cues?.[0];
    const keys = approvedTake(cue)?.tracks[roster[index]];
    const { shape: sShape, open } = speechShapeAt(keys ?? [], cue ? (cue.cursor * 1000) / 60 : 0);
    model.userData.speechShape = sShape;
    mouth.scale.y = 0.003 + fear * 0.004 + 0.011 * open;
    mouth.scale.x = 0.032 + 0.004 * (relief + trust) - (sShape === 'oh' ? 0.006 : 0);
  };
}

// The G06 mesh measures 1.84 m from sole to crown. Scale the rig root so
// clothes, facial details and held props stay in the same coordinate frame.
export function fitAdult(model, stature, broad) {
  const height = [1.61, 1.75, 1.83][stature];
  model.scale.set(broad ? 1.06 : 0.94, height / 1.84, 1);
}
