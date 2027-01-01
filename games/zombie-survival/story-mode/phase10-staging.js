// Three.js procedural prop staging for Phase 10 (C4, D1, D2, D3, D4, K2, I1).
// Mirrors every authored Phase 10 setpiece from Second-Bell-Campaign.md with distance culling.
import * as T from 'three';
import phase10Stops from './phase10-stops.json';

const PALETTE = {
  iron: 0x3b444b,
  brass: 0xc29b4d,
  cream: 0xe6e0d2,
  chalk: 0xebe8df,
  red: 0xb1362a,
  amber: 0xe8a838,
  orange: 0xd96824,
  blue: 0x2e648c,
  green: 0x2c6e58,
  slate: 0x4f5f69,
  wood: 0x6f5138,
  white: 0xf4f3ef,
  dark: 0x20252a,
};

function makeBox(parent, x, y, z, w, h, d, color, roughness = 0.62) {
  const m = new T.Mesh(
    new T.BoxGeometry(w, h, d),
    new T.MeshStandardMaterial({ color, roughness }),
  );
  m.position.set(x, y, z);
  m.castShadow = true;
  m.receiveShadow = true;
  parent.add(m);
  return m;
}

function makeCyl(parent, x, y, z, r, h, color, roughness = 0.5) {
  const m = new T.Mesh(
    new T.CylinderGeometry(r, r, h, 16),
    new T.MeshStandardMaterial({ color, roughness }),
  );
  m.position.set(x, y, z);
  m.castShadow = true;
  m.receiveShadow = true;
  parent.add(m);
  return m;
}

/**
 * Stages bespoke Phase 10 finale props in Karst Valley world space (+X east, -Z north).
 * Returns an updater `(playerPose, state, timeSeconds)` that animates live signals & lamps.
 */
export function stagePhase10(scene, world) {
  const root = new T.Group();
  root.name = 'Phase10_Story_Staging';
  scene.add(root);

  const animated = {
    choirBars: [],
    choirNeedle: null,
    choirHorn: null,
    deskLamp: null,
    shutterL: null,
    shutterR: null,
    springClips: [],
    cupHookGlow: null,
  };

  function anchorGroup(q) {
    const g = new T.Group();
    g.name = 'P10_' + q.id;
    g.position.set(q.x, world.ground(q.x, q.z), -q.z);
    root.add(g);
    return g;
  }

  for (const q of phase10Stops) {
    const g = anchorGroup(q);
    if (q.id === 'ballast_test_drums') {
      // C4 water drums & catch mark
      makeCyl(g, -0.7, 0.45, 0, 0.3, 0.9, PALETTE.blue, 0.55);
      makeCyl(g, 0.7, 0.45, 0, 0.3, 0.9, PALETTE.blue, 0.55);
      makeBox(g, 0, 0.05, 0.85, 2.2, 0.06, 0.18, PALETTE.amber, 0.5);
    } else if (q.id === 'certificate_board_review') {
      // D1 three-row certificate board (LINE, BRAKE, WITNESS)
      makeBox(g, 0, 1.35, 0, 2.1, 1.3, 0.12, PALETTE.slate, 0.68);
      for (const offset of [-0.62, 0, 0.62]) {
        makeBox(g, offset, 1.35, 0.08, 0.52, 0.95, 0.03, PALETTE.cream, 0.85);
      }
    } else if (q.id === 'valve_hall_isolate') {
      // D3 public white pipe vs repainted white service pipe
      makeCyl(g, -0.45, 1.1, 0, 0.14, 2.2, PALETTE.white, 0.48);
      makeCyl(g, 0.45, 1.1, 0, 0.14, 2.2, PALETTE.cream, 0.75);
      makeBox(g, 0, 1.2, 0.18, 1.4, 0.08, 0.08, PALETTE.brass, 0.38);
    } else if (q.id === 'muster_plan_commit') {
      // D4 muster table + Inez desk lamp (clicks off when all 3 certificates held)
      makeBox(g, 0, 0.76, 0, 1.8, 0.09, 0.95, PALETTE.wood, 0.72);
      const lamp = makeBox(g, 0.55, 1.1, -0.1, 0.24, 0.2, 0.2, PALETTE.amber, 0.3);
      lamp.material.emissive = new T.Color(PALETTE.amber);
      lamp.material.emissiveIntensity = 1.0;
      animated.deskLamp = lamp;
    } else if (q.id === 'choir_boss') {
      // D2 B08 The Choir: 3 gantry rails, vibrating horn cone, alternating white bars, red needle, shutters
      for (const offset of [-2.0, 0, 2.0]) {
        makeBox(g, offset, 1.4, -0.6, 0.18, 2.8, 0.18, PALETTE.iron, 0.6);
        const bar = makeBox(g, offset, 2.9, -0.5, 0.55, 0.12, 0.06, PALETTE.white, 0.3);
        bar.material.emissive = new T.Color(PALETTE.white);
        bar.material.emissiveIntensity = 0.2;
        animated.choirBars.push(bar);
      }
      const horn = makeCyl(g, 0, 2.4, -0.2, 0.38, 0.68, PALETTE.slate, 0.45);
      horn.rotation.x = Math.PI / 2;
      animated.choirHorn = horn;
      const needle = makeBox(g, 0, 1.85, 0.12, 0.05, 0.48, 0.05, PALETTE.red, 0.3);
      needle.material.emissive = new T.Color(PALETTE.red);
      needle.material.emissiveIntensity = 0.85;
      animated.choirNeedle = needle;
      animated.shutterL = makeBox(g, -0.95, 1.2, 0.6, 0.8, 1.6, 0.08, PALETTE.iron, 0.65);
      animated.shutterR = makeBox(g, 0.95, 1.2, 0.6, 0.8, 1.6, 0.08, PALETTE.iron, 0.65);
    } else if (q.id === 'stamp_departure_board') {
      // K2 three-leaf hinged departure board + waist-high card shelf + 3 spring clips
      makeBox(g, 0, 0.88, 0.35, 3.0, 0.1, 0.5, PALETTE.wood, 0.7);
      for (const offset of [-1.0, 0, 1.0]) {
        makeBox(g, offset, 1.65, 0, 0.92, 1.25, 0.09, PALETTE.dark, 0.72);
        const clip = makeBox(g, offset, 2.38, 0.08, 0.22, 0.18, 0.08, PALETTE.brass, 0.35);
        animated.springClips.push(clip);
      }
    } else if (q.id === 'hook_and_two_taps') {
      // I1 memorial chalk ellipse + worn cup hook + quiet sliver indicator
      makeBox(g, 0, 1.35, 0, 1.1, 1.4, 0.08, PALETTE.slate, 0.68);
      makeCyl(g, 0, 1.22, 0.12, 0.08, 0.18, PALETTE.cream, 0.35);
      const indicator = makeBox(g, 0.38, 1.05, 0.08, 0.14, 0.14, 0.06, PALETTE.green, 0.4);
      indicator.material.emissive = new T.Color(PALETTE.green);
      indicator.material.emissiveIntensity = 0.0; // sliver stays quiet
      animated.cupHookGlow = indicator;
    } else {
      makeBox(g, 0, 0.42, 0, 0.4, 0.84, 0.4, PALETTE.slate, 0.7);
      makeBox(g, 0, 0.94, 0, 0.5, 0.12, 0.5, PALETTE.brass, 0.4);
    }
  }

  return function update(player, state, t = 0) {
    if (animated.deskLamp) {
      const certs = Array.isArray(state?.certificates) ? state.certificates : [];
      const allThree = ['Line', 'Brake', 'Witness'].every((c) => certs.includes(c));
      animated.deskLamp.material.emissiveIntensity = allThree ? 0.0 : 0.95;
    }
    animated.choirBars.forEach((bar, i) => {
      const active = Math.floor(t * 1.6) % 3 === i;
      bar.material.emissiveIntensity = state?.phase10?.quiet_valley_committed
        ? 0.0
        : active
          ? 1.35
          : 0.12;
    });
    if (animated.choirHorn) {
      animated.choirHorn.scale.setScalar(
        state?.phase10?.quiet_valley_committed ? 1.0 : 1.0 + 0.04 * Math.sin(t * 18.0),
      );
    }
    if (animated.choirNeedle) {
      animated.choirNeedle.rotation.z = state?.phase10?.quiet_valley_committed
        ? -0.95
        : Math.sin(t * 2.2) * 0.55;
    }
    if (animated.shutterL && animated.shutterR) {
      const closed = Boolean(state?.phase10?.quiet_valley_committed);
      animated.shutterL.position.x = closed ? -0.45 : -0.95;
      animated.shutterR.position.x = closed ? 0.45 : 0.95;
    }
    animated.springClips.forEach((clip, i) => {
      const docked = Number(state?.phase10?.cable_loads_docked ?? 0);
      clip.position.y = i < docked ? 2.15 : 2.38;
    });
    if (animated.cupHookGlow) {
      // Sliver remains strictly quiet in the ending cut.
      animated.cupHookGlow.material.emissiveIntensity = 0.0;
    }
    for (const child of root.children) {
      if (!player) continue;
      const dx = child.position.x - player.x;
      const dz = -child.position.z - player.z;
      child.visible = dx * dx + dz * dz <= 320 * 320;
    }
  };
}
