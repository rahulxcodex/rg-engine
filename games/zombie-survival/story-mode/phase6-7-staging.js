// Three.js procedural prop staging for Phase 6 (A3-A4, B1-B4, C1-C4) and Phase 7 (D1-D4, H1-H4).
// Mirrors every "New prop and staging pass" from Second-Bell-Campaign.md with distance culling.
import * as T from 'three';
import phase6Stops from './phase6-stops.json';
import phase6Jobs from './phase6-jobs.json';
import phase7Stops from './phase7-stops.json';
import phase7Jobs from './phase7-jobs.json';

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
  glow: 0xd9f2dc,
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
 * Stages bespoke Phase 6 & 7 story props in Karst Valley world space (+X east, -Z north).
 * Returns an updater `(playerPose, state, timeSeconds)` that animates live props & signals.
 */
export function stagePhase67(scene, world) {
  const root = new T.Group();
  root.name = 'Phase67_Story_Staging';
  scene.add(root);

  const animated = {
    tapeReels: [],
    onAirLamp: null,
    counterweight: null,
    contraryFlag: null,
    laneLights: [],
    quenchGlows: [],
    modelTown: null,
    coilRack: null,
  };

  function anchorGroup(q) {
    const g = new T.Group();
    g.name = 'P67_' + q.id;
    g.position.set(q.x, world.ground(q.x, q.z), -q.z);
    root.add(g);
    return g;
  }

  for (const q of [...phase6Stops, ...phase7Stops]) {
    const g = anchorGroup(q);
    if (q.id === 'r06_chair') {
      // A4 empty chair with chalk arc and short caster
      makeBox(g, 0, 0.45, 0, 0.5, 0.08, 0.5, PALETTE.wood, 0.72);
      makeBox(g, 0, 0.85, -0.22, 0.5, 0.72, 0.07, PALETTE.wood, 0.72);
      makeCyl(g, 0, 0.02, 0, 0.75, 0.03, PALETTE.chalk, 0.9);
      makeBox(g, 0.18, 0.18, 0.18, 0.08, 0.36, 0.08, PALETTE.brass, 0.4);
    } else if (q.id === 'lead_in_tape' || q.id === 'splice_phrase' || q.id === 'voice_choice') {
      // B1/B3 reel-to-reel recorder, double glass divider, and red on-air lamp
      makeBox(g, 0, 0.75, 0, 1.4, 0.88, 0.65, PALETTE.slate, 0.58);
      for (const side of [-0.32, 0.32]) {
        const reel = makeCyl(g, side, 1.24, 0.05, 0.24, 0.06, PALETTE.iron, 0.35);
        reel.rotation.x = Math.PI / 2;
        animated.tapeReels.push(reel);
      }
      if (q.id === 'voice_choice') {
        const lamp = makeBox(g, 0, 1.62, 0.12, 0.26, 0.12, 0.1, PALETTE.red, 0.25);
        lamp.material.emissive = new T.Color(PALETTE.red);
        lamp.material.emissiveIntensity = 0.8;
        animated.onAirLamp = lamp;
      }
    } else if (q.id === 'gauge_shadows') {
      // C1 flood gauge post with blue high-water mark
      makeBox(g, 0, 1.35, 0, 0.26, 2.7, 0.14, PALETTE.cream, 0.75);
      makeBox(g, 0, 1.85, 0.08, 0.32, 0.12, 0.04, PALETTE.blue, 0.4);
    } else if (q.id === 'bathers_boss') {
      // C3 drained pool lane lines + 3 lit lane indicator posts
      for (let i = -1; i <= 1; i++) {
        makeBox(g, i * 1.35, 0.22, 0, 0.12, 0.12, 3.8, PALETTE.red, 0.55);
        const bulb = makeBox(g, i * 1.35, 1.35, -1.9, 0.2, 0.2, 0.14, PALETTE.amber, 0.3);
        bulb.material.emissive = new T.Color(PALETTE.amber);
        bulb.material.emissiveIntensity = 0.5;
        animated.laneLights.push(bulb);
      }
    } else if (q.id === 'model_town') {
      // C4 scale model town lighting up independent dam cable
      const model = makeBox(g, 0, 0.72, 0, 1.8, 0.22, 1.4, PALETTE.slate, 0.6);
      makeBox(g, -0.35, 0.94, 0, 0.32, 0.26, 0.28, PALETTE.cream, 0.6);
      makeBox(g, 0.38, 0.98, 0.12, 0.26, 0.34, 0.24, PALETTE.amber, 0.4);
      animated.modelTown = model;
    } else if (q.id === 'slack_counterweight' || q.id === 'r07_flag') {
      // D2 swinging counterweight block & contrary flag
      makeBox(g, -0.95, 1.8, 0, 0.16, 3.6, 0.16, PALETTE.iron, 0.55);
      makeBox(g, 0.95, 1.8, 0, 0.16, 3.6, 0.16, PALETTE.iron, 0.55);
      if (q.id === 'slack_counterweight') {
        animated.counterweight = makeBox(g, 0, 1.75, 0, 1.2, 0.85, 0.65, PALETTE.iron, 0.6);
      } else {
        const flag = makeBox(g, 0.28, 1.6, 0, 0.55, 0.34, 0.05, PALETTE.red, 0.5);
        animated.contraryFlag = flag;
      }
    } else if (q.id === 'apron_boss') {
      // H3 twin quench bays with orange floor glow strips
      for (const side of [-1.8, 1.8]) {
        makeBox(g, side, 0.12, 0, 1.4, 0.24, 2.2, PALETTE.iron, 0.6);
        const glow = makeBox(g, side, 0.26, 0, 1.1, 0.04, 1.8, PALETTE.orange, 0.35);
        glow.material.emissive = new T.Color(PALETTE.orange);
        glow.material.emissiveIntensity = 0.7;
        animated.quenchGlows.push(glow);
      }
    } else if (q.id === 'deliver_coupling') {
      // H1 freight lift coupling + coil carbine rack
      const rack = makeBox(g, 0, 0.85, 0, 1.3, 1.1, 0.5, PALETTE.brass, 0.4);
      animated.coilRack = rack;
    } else {
      makeBox(g, 0, 0.42, 0, 0.4, 0.84, 0.4, PALETTE.slate, 0.7);
      makeBox(g, 0, 0.94, 0, 0.5, 0.12, 0.5, PALETTE.amber, 0.45);
    }
  }

  for (const job of [...phase6Jobs, ...phase7Jobs]) {
    const start = job.tasks[0];
    if (!start) continue;
    const g = anchorGroup(start);
    makeCyl(g, 0, 0.5, 0, 0.18, 1.0, PALETTE.blue, 0.55);
    makeBox(g, 0, 1.12, 0, 0.32, 0.26, 0.32, PALETTE.glow, 0.4);
  }

  return function update(player, state, t = 0) {
    animated.tapeReels.forEach((reel, i) => {
      reel.rotation.z = t * (i % 2 ? -1.1 : 1.1);
    });
    if (animated.onAirLamp) {
      const publicCut = state?.choices?.Voice === 'A';
      animated.onAirLamp.material.emissiveIntensity = publicCut
        ? 1.4
        : Math.sin(t * 2.5) > 0
          ? 0.5
          : 0.1;
    }
    if (animated.counterweight) {
      animated.counterweight.position.y = 1.75 + Math.sin(t * 1.6) * 0.65;
    }
    if (animated.contraryFlag) {
      animated.contraryFlag.position.y = 1.55 - Math.sin(t * 1.6) * 0.42;
    }
    animated.laneLights.forEach((bulb, i) => {
      const active = Math.floor(t * 0.8) % 3 === i;
      bulb.material.emissiveIntensity = active ? 1.5 : 0.2;
    });
    animated.quenchGlows.forEach((glow, i) => {
      const pulse = 0.45 + 0.45 * Math.sin(t * 2.2 + i * Math.PI);
      glow.material.emissiveIntensity = pulse;
    });
    if (animated.modelTown && state?.phase6?.dam_cable_revealed) {
      animated.modelTown.rotation.y = 0.0;
    }
    if (animated.coilRack) {
      animated.coilRack.visible = !state?.phase7?.coil_carbine_unlocked;
    }
    for (const child of root.children) {
      if (!player) continue;
      const dx = child.position.x - player.x;
      const dz = -child.position.z - player.z;
      child.visible = dx * dx + dz * dz <= 320 * 320;
    }
  };
}
