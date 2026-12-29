import { approvedTake } from './voice-p06.js';
import * as T from 'three';
import { roster } from './people-p06.js';

// Timings are absolute milliseconds from an approved take, never simulation inputs.
export function viseme(keys, ms) {
  let amount = 0;
  for (const { start, end, open } of keys) {
    const weight = Math.max(0, Math.min(1, (ms - start + 40) / 40, (end + 40 - ms) / 40));
    amount = Math.max(amount, weight * open);
  }
  return Math.min(1, amount);
}

// Model-space offsets match the G06 rest pose. Attach preserves the bind transform.
export function fitCast(model, index) {
  model.userData.rosterId = roster[index];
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
    return { side, x, brow, lid, pupil };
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
    const blink = Math.max(0, 1 - Math.abs(((s.ticks + index * 71) % 209) - 5) / 5);
    for (const { side, x, brow, lid, pupil } of eyes) {
      brow.rotation.z = side * (0.08 - fear * 0.39 + relief * 0.16);
      brow.position.y = 1.731 + fear * 0.006;
      lid.visible = blink > 0;
      lid.scale.y = 0.019 * blink;
      lid.position.y = 1.705 + 0.018 * (1 - blink);
      pupil.visible = blink < 0.6;
      pupil.position.x = x + 0.004 * Math.tanh(focus);
    }
    const cue = !s.hurt && s.cues?.[0];
    const keys = approvedTake(cue)?.tracks[roster[index]];
    mouth.scale.y =
      0.003 + fear * 0.004 + 0.011 * viseme(keys ?? [], cue ? (cue.cursor * 1000) / 60 : 0);
    mouth.scale.x = 0.032 + 0.004 * (relief + trust);
  };
}

// The G06 mesh measures 1.84 m from sole to crown. Scale the rig root so
// clothes, facial details and held props stay in the same coordinate frame.
export function fitAdult(model, stature, broad) {
  const height = [1.61, 1.75, 1.83][stature];
  model.scale.set(broad ? 1.06 : 0.94, height / 1.84, 1);
}
