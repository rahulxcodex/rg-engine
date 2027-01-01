// Three.js procedural prop staging for Phase 8 (H1, G4, G3, G1, F3, J4, K3, K1, K4)
// and Phase 9 (K4, J2, I2, E1, A3, A4, B2, B4, C1, C3).
// Mirrors every authored prop and setpiece from Second-Bell-Campaign.md with distance culling.
import * as T from 'three';
import phase8Stops from './phase8-stops.json';
import phase9Stops from './phase9-stops.json';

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
  linen: 0xf1eee6,
  char: 0x262524,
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
 * Stages bespoke Phase 8 & 9 story props in Karst Valley world space (+X east, -Z north).
 * Returns an updater `(playerPose, state, timeSeconds)` that animates live props & signals.
 */
export function stagePhase89(scene, world) {
  const root = new T.Group();
  root.name = 'Phase89_Story_Staging';
  scene.add(root);

  const animated = {
    alarmLamp: null,
    coupledCable: null,
    hoodedLampGlow: null,
    horns: [],
    sheetFlags: [],
    washoutBeacon: null,
  };

  function anchorGroup(q) {
    const g = new T.Group();
    g.name = 'P89_' + q.id;
    g.position.set(q.x, world.ground(q.x, q.z), -q.z);
    root.add(g);
    return g;
  }

  for (const q of [...phase8Stops, ...phase9Stops]) {
    const g = anchorGroup(q);
    if (q.id === 'r08_balconies') {
      // G4 relay tenement chipped insulator post + singing wire
      makeBox(g, 0, 1.1, 0, 0.22, 2.2, 0.22, PALETTE.wood, 0.78);
      makeCyl(g, 0, 2.25, 0.14, 0.11, 0.22, PALETTE.cream, 0.35);
      makeBox(g, 0, 1.4, 0.16, 1.8, 0.04, 0.04, PALETTE.brass, 0.4);
    } else if (q.id === 'hearing_testimony' || q.id === 'chair_choice') {
      // F3 municipal baths long table + silent alarm lamp
      makeBox(g, 0, 0.72, 0, 2.4, 0.1, 0.9, PALETTE.wood, 0.72);
      makeBox(g, -0.95, 0.36, 0, 0.12, 0.72, 0.7, PALETTE.iron, 0.6);
      makeBox(g, 0.95, 0.36, 0, 0.12, 0.72, 0.7, PALETTE.iron, 0.6);
      if (q.id === 'chair_choice') {
        const lamp = makeBox(g, 0, 1.55, 0, 0.22, 0.18, 0.14, PALETTE.red, 0.28);
        lamp.material.emissive = new T.Color(PALETTE.red);
        lamp.material.emissiveIntensity = 0.6;
        animated.alarmLamp = lamp;
      }
    } else if (q.id === 'number_48_beds') {
      // K3 48-bed rail shelter numbering board
      makeBox(g, 0, 1.25, 0, 1.8, 1.2, 0.12, PALETTE.slate, 0.68);
      makeBox(g, -0.45, 1.25, 0.08, 0.65, 0.9, 0.03, PALETTE.chalk, 0.85);
      makeBox(g, 0.45, 1.25, 0.08, 0.65, 0.9, 0.03, PALETTE.chalk, 0.85);
    } else if (q.id === 'coupled_boss') {
      // K1 B07 test wagon painted centerline + deforming safety cable + freight hook
      makeBox(g, 0, 0.08, 0, 0.18, 0.04, 4.2, PALETTE.chalk, 0.9);
      const cable = makeBox(g, 0, 1.15, 0, 2.2, 0.06, 0.06, PALETTE.amber, 0.42);
      animated.coupledCable = cable;
      makeBox(g, 0, 2.4, -1.6, 0.24, 0.42, 0.24, PALETTE.orange, 0.45);
    } else if (q.id === 'washout_clock') {
      // K4 washout departure clock & signal beacon
      makeCyl(g, 0, 1.25, 0, 0.12, 2.5, PALETTE.iron, 0.55);
      const beacon = makeBox(g, 0, 2.55, 0, 0.34, 0.34, 0.18, PALETTE.amber, 0.3);
      beacon.material.emissive = new T.Color(PALETTE.amber);
      beacon.material.emissiveIntensity = 0.55;
      animated.washoutBeacon = beacon;
    } else if (q.id === 'spoil_bandages_lamp') {
      // I2 hooded lamp stand (IC33)
      makeCyl(g, 0, 0.55, 0, 0.12, 1.1, PALETTE.iron, 0.55);
      const glow = makeBox(g, 0, 1.18, 0, 0.28, 0.3, 0.24, PALETTE.amber, 0.25);
      glow.material.emissive = new T.Color(PALETTE.amber);
      glow.material.emissiveIntensity = 0.9;
      animated.hoodedLampGlow = glow;
    } else if (q.id === 'three_horns_r09') {
      // B4 three ridge horns + charred pine snag for R09
      makeCyl(g, -1.4, 1.5, 0.6, 0.2, 3.0, PALETTE.char, 0.92);
      for (const offset of [-1.2, 0, 1.2]) {
        const horn = makeCyl(g, offset, 2.1, -0.6, 0.26, 0.55, PALETTE.slate, 0.5);
        horn.rotation.x = Math.PI / 2;
        animated.horns.push(horn);
      }
    } else if (q.id === 'bedsheet_line' || q.id === 'parallel_walkways') {
      // C1/C3 tied white bed sheets guiding groups of eight
      for (const offset of [-1.1, 0, 1.1]) {
        const sheet = makeBox(g, offset, 1.45, 0, 0.65, 1.2, 0.04, PALETTE.linen, 0.85);
        animated.sheetFlags.push(sheet);
      }
    } else {
      makeBox(g, 0, 0.42, 0, 0.4, 0.84, 0.4, PALETTE.slate, 0.7);
      makeBox(g, 0, 0.94, 0, 0.5, 0.12, 0.5, PALETTE.green, 0.45);
    }
  }

  return function update(player, state, t = 0) {
    if (animated.alarmLamp) {
      const councilChair = state?.choices?.Chair === 'B';
      animated.alarmLamp.material.emissiveIntensity = councilChair
        ? 0.25 + 0.15 * Math.sin(t * 1.5)
        : 0.75 + 0.65 * Math.sin(t * 3.0);
    }
    if (animated.coupledCable) {
      const slack = Math.sin(t * 2.1) > 0;
      animated.coupledCable.position.y = slack ? 0.68 : 1.32;
      animated.coupledCable.rotation.z = slack ? 0.04 : -0.04;
    }
    if (animated.hoodedLampGlow) {
      animated.hoodedLampGlow.material.emissiveIntensity = state?.phase9?.hooded_lamp_granted
        ? 1.4
        : 0.45 + 0.35 * Math.sin(t * 2.0);
    }
    animated.horns.forEach((horn, i) => {
      const aimed = state?.phase9?.horns_aimed === 3;
      horn.rotation.z = aimed ? 0 : Math.sin(t * 0.9 + i) * 0.35;
    });
    animated.sheetFlags.forEach((sheet, i) => {
      sheet.rotation.y = Math.sin(t * 1.4 + i * 0.9) * 0.18;
    });
    if (animated.washoutBeacon) {
      animated.washoutBeacon.material.emissiveIntensity = state?.phase8?.final_timetable_unlocked
        ? 1.5
        : 0.45 + 0.45 * Math.sin(t * 2.6);
    }
    for (const child of root.children) {
      if (!player) continue;
      const dx = child.position.x - player.x;
      const dz = -child.position.z - player.z;
      child.visible = dx * dx + dz * dz <= 320 * 320;
    }
  };
}
