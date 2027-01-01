// Three.js procedural & GLB prop staging for Phase 4 (H, G, F) and Phase 5 (E, A).
// Mirrors every "New prop and staging pass" from Second-Bell-Campaign.md with clean fallbacks.
import * as T from 'three';
import phase4Stops from './phase4-stops.json';
import phase4Jobs from './phase4-jobs.json';
import phase5Stops from './phase5-stops.json';
import phase5Jobs from './phase5-jobs.json';

const PALETTE = {
  iron: 0x3f474d,
  brass: 0xc29b4d,
  cream: 0xe6e0d2,
  velvet: 0x6b283a,
  lime: 0xd9e0d5,
  chalk: 0xedeae1,
  orange: 0xd46a2a,
  green: 0x2c6e58,
  amber: 0xe8a838,
  slate: 0x52616b,
  red: 0xa63228,
  wood: 0x73523a,
};

function makeBox(parent, x, y, z, w, h, d, color, roughness = 0.65) {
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
 * Stages bespoke Phase 4 & 5 story props in Karst Valley world space (+X east, -Z north).
 * Returns an updater `(playerPose, state, timeSeconds)` that animates live props & signals.
 */
export function stagePhase45(scene, world) {
  const root = new T.Group();
  root.name = 'Phase45_Story_Staging';
  scene.add(root);

  const animated = {
    drum: null,
    ringLamps: [],
    fanBlades: [],
    mirrorDisc: null,
    cradle: null,
    beacon: null,
    memorialBoard: null,
    dinnerTables: [],
  };

  function anchorGroup(q) {
    const g = new T.Group();
    g.name = 'P45_' + q.id;
    g.position.set(q.x, world.ground(q.x, q.z), -q.z);
    root.add(g);
    return g;
  }

  for (const q of [...phase4Stops, ...phase5Stops]) {
    const g = anchorGroup(q);
    if (q.id === 'press_wheel' || q.id === 'r04_drum') {
      // H2 Paper press inspection drum + exterior wheel
      makeBox(g, 0, 0.72, 0, 1.5, 1.44, 0.9, PALETTE.iron, 0.55);
      const drum = makeCyl(g, 0, 1.15, 0, 0.42, 1.1, PALETTE.cream, 0.42);
      drum.rotation.z = Math.PI / 2;
      if (q.id === 'r04_drum') {
        animated.drum = drum;
        // Crescent dent marker ring
        makeBox(g, 0.25, 1.58, 0, 0.08, 0.08, 0.24, PALETTE.brass, 0.35);
      }
      makeCyl(g, 0.95, 1.0, 0, 0.34, 0.08, PALETTE.red, 0.5).rotation.z = Math.PI / 2;
    } else if (q.id.startsWith('exchange_') || q.id === 'ana_call') {
      // G2 Phone bank switchboard & indicator lamps
      makeBox(g, 0, 0.9, 0, 1.1, 1.8, 0.42, PALETTE.slate, 0.6);
      const lamp = makeBox(g, 0, 1.56, 0.24, 0.16, 0.12, 0.08, PALETTE.amber, 0.3);
      lamp.material.emissive = new T.Color(PALETTE.amber);
      lamp.material.emissiveIntensity = 0.6;
      animated.ringLamps.push(lamp);
      makeBox(g, 0.22, 1.0, 0.28, 0.14, 0.24, 0.12, PALETTE.cream, 0.4);
    } else if (q.id === 'usher_boss') {
      // F4 Hearing hall stage rail, velvet rope, and mic lectern
      makeBox(g, 0, 0.52, 0, 2.2, 0.08, 0.08, PALETTE.brass, 0.35);
      makeBox(g, -1.05, 0.26, 0, 0.08, 0.52, 0.08, PALETTE.brass, 0.35);
      makeBox(g, 1.05, 0.26, 0, 0.08, 0.52, 0.08, PALETTE.brass, 0.35);
      makeBox(g, 0, 0.42, 0.9, 2.4, 0.14, 0.08, PALETTE.velvet, 0.85);
      makeBox(g, 0, 0.72, -0.7, 0.65, 1.44, 0.45, PALETTE.wood, 0.7);
    } else if (q.id === 'names_choice') {
      // F4 Public memorial board (visible after Publish decision)
      const board = makeBox(g, 0, 1.25, 0, 2.2, 1.4, 0.12, PALETTE.wood, 0.72);
      makeBox(g, 0, 1.25, 0.07, 2.0, 1.2, 0.02, PALETTE.cream, 0.5);
      animated.memorialBoard = board;
    } else if (q.id === 'survey_mirror' || q.id === 'r05_rim') {
      // E2 Survey tripod mirror & glint stone
      makeCyl(g, 0, 0.6, 0, 0.05, 1.2, PALETTE.orange, 0.55);
      const disc = makeCyl(g, 0, 1.28, 0, 0.32, 0.05, PALETTE.chalk, 0.18);
      disc.rotation.x = Math.PI / 2 - 0.25;
      if (q.id === 'r05_rim') animated.mirrorDisc = disc;
    } else if (q.id === 'cradle_balance' || q.id === 'cradle_ride') {
      // E2/E3 Rock cradle basket & timber frame
      const cradle = makeBox(g, 0, 0.9, 0, 1.8, 0.8, 1.4, PALETTE.wood, 0.78);
      makeBox(g, -0.85, 1.5, -0.65, 0.12, 3.0, 0.12, PALETTE.iron, 0.6);
      makeBox(g, 0.85, 1.5, -0.65, 0.12, 3.0, 0.12, PALETTE.iron, 0.6);
      if (q.id === 'cradle_ride') animated.cradle = cradle;
    } else if (q.id === 'extractor_fans') {
      // A1/A2 Twin extractor fan housings with spinning blades
      for (const side of [-1.2, 1.2]) {
        makeCyl(g, side, 1.4, 0, 0.95, 0.45, PALETTE.iron, 0.6).rotation.x = Math.PI / 2;
        const blade = makeBox(g, side, 1.4, 0.25, 1.6, 0.18, 0.05, PALETTE.slate, 0.5);
        animated.fanBlades.push(blade);
      }
    } else if (q.id === 'gallery_grille') {
      // A2 Brass grille + 3 dinner tables of 8 seats behind it
      for (let i = -2; i <= 2; i++) makeBox(g, i * 0.4, 1.2, 0, 0.06, 2.4, 0.06, PALETTE.brass, 0.4);
      for (let t = 0; t < 3; t++) {
        const tbl = makeBox(g, (t - 1) * 1.9, 0.42, -2.1, 1.4, 0.1, 0.85, PALETTE.wood, 0.75);
        animated.dinnerTables.push(tbl);
      }
    } else if (q.id === 'rigger_boss') {
      // A3 Swinging hoist hook & twin lift decks
      makeBox(g, 0, 0.25, 0, 3.0, 0.18, 2.0, PALETTE.iron, 0.65);
      makeBox(g, 0, 2.6, 0, 0.14, 3.2, 0.14, PALETTE.orange, 0.5);
      const hook = makeBox(g, 0, 1.6, 0, 0.35, 0.48, 0.22, PALETTE.orange, 0.4);
      animated.beacon = hook;
    } else {
      // Grounded survey marker / prop post
      makeBox(g, 0, 0.45, 0, 0.42, 0.9, 0.42, PALETTE.slate, 0.7);
      makeBox(g, 0, 0.98, 0, 0.52, 0.12, 0.52, PALETTE.brass, 0.45);
    }
  }

  for (const job of [...phase4Jobs, ...phase5Jobs]) {
    const start = job.tasks[0];
    if (!start) continue;
    const g = anchorGroup(start);
    makeCyl(g, 0, 0.5, 0, 0.18, 1.0, PALETTE.green, 0.55);
    makeBox(g, 0, 1.12, 0, 0.32, 0.26, 0.32, PALETTE.amber, 0.4);
  }

  return function update(player, state, t = 0) {
    if (animated.drum && !(state?.phase4?.press_stopped)) {
      animated.drum.rotation.x = t * 1.4;
    }
    animated.ringLamps.forEach((lamp, i) => {
      const pulse = Math.sin(t * 5 - i * 1.6) > 0.3;
      lamp.material.emissiveIntensity = pulse ? 1.4 : 0.2;
    });
    animated.fanBlades.forEach((blade, i) => {
      blade.rotation.z = t * (i % 2 ? -4.2 : 4.2);
    });
    if (animated.mirrorDisc) {
      animated.mirrorDisc.rotation.z = Math.sin(t * 0.5) * 0.18;
    }
    if (animated.cradle) {
      animated.cradle.position.y = 0.9 + Math.sin(t * 0.9) * 0.35;
    }
    if (animated.beacon) {
      animated.beacon.position.y = 1.7 + Math.sin(t * 1.5) * 0.45;
    }
    if (animated.memorialBoard) {
      animated.memorialBoard.visible = state?.choices?.Names !== 'B';
    }
    // Distance culling for clean frame rates across the 8x6 km valley.
    for (const child of root.children) {
      if (!player) continue;
      const dx = child.position.x - player.x;
      const dz = -child.position.z - player.z;
      child.visible = dx * dx + dz * dz <= 320 * 320;
    }
  };
}
