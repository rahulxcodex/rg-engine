import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { CAST_PERFORMANCE_SPECS, bindCastPerformance } from '../performance-cast.js';
import { INFECTED_PERFORMANCE_SPECS, detectInfectedKind } from '../performance-infected.js';
import { animateCast } from '../district-cast.js';
import { animate, dress } from '../body-p05.js';

globalThis.self = globalThis;
globalThis.createImageBitmap = async () => ({ width: 1, height: 1 });

const repoRoot = new URL('../../../../', import.meta.url);
const audit = JSON.parse(
  fs.readFileSync(new URL('../data/performance_checks_audit.json', import.meta.url), 'utf8'),
);

async function loadGlb(relPath) {
  const raw = fs.readFileSync(new URL(relPath, repoRoot));
  return new GLTFLoader().parseAsync(
    raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength),
    '',
  );
}

test('audit report covers all 20 named cast and 10 infected rigs & clips separately', () => {
  assert.equal(audit.cast_total, 20);
  assert.equal(audit.cast_ok, 20);
  assert.equal(audit.infected_total, 10);
  assert.equal(audit.infected_ok, 10);
  for (const entry of [...audit.cast, ...audit.infected]) {
    assert.equal(entry.rig.ok, true, `${entry.id} rig check failed`);
    assert.equal(entry.clips.ok, true, `${entry.id} clips check failed`);
    assert.equal(entry.rig.joint_count, 53, `${entry.id} joint count != 53`);
    assert.equal(entry.rig.has_anatomy, true, `${entry.id} missing anatomy bones`);
    assert.equal(entry.rig.grounded, true, `${entry.id} not grounded`);
    for (const c of entry.clips.details) {
      assert.equal(c.valid, true, `${entry.id} static/invalid clip ${c.name}`);
      assert.ok(c.moving_channels >= 4, `${entry.id} clip ${c.name} has too few moving channels`);
    }
  }
});

test('all 20 named cast bodies bind live onto real P4 GLBs across conversation, traversal, and low light', async () => {
  const entries = Object.entries(CAST_PERFORMANCE_SPECS);
  assert.equal(entries.length, 20);

  for (const [id, spec] of entries) {
    const { scene, animations } = await loadGlb(`blender/exports/phase04/${spec.glb}`);
    const binding = bindCastPerformance(scene, id, animations, { mode: 'conversation' });

    // All brief props attached
    for (const propName of spec.props) {
      assert.ok(binding.parts[propName], `${id} missing live prop ${propName}`);
    }
    assert.equal(binding.inspect().heightCm, spec.heightCm);

    // Conversation mode
    binding.update(0.6, true, 0.2, { mode: 'conversation', lighting: 'close_conversation' });
    let snap = binding.inspect();
    assert.equal(snap.mode, 'conversation');
    assert.equal(snap.lighting, 'close_conversation');
    assert.ok(snap.weights.talk > 0.8, `${id} talk clip weight missing`);

    // Traversal mode (Walk clip active!)
    binding.update(1.2, false, 0, { mode: 'traversal', speed: 1.4, lighting: 'daylight' });
    snap = binding.inspect();
    assert.equal(snap.mode, 'traversal');
    assert.ok(snap.weights.walk > 0.8, `${id} walk clip weight missing`);

    // Low-light mode
    binding.update(1.8, false, -0.15, { mode: 'idle', lighting: 'low_light' });
    snap = binding.inspect();
    assert.equal(snap.lighting, 'low_light');

    // Spot-check signature character rules
    if (id === 'CAST_Lev_Orra') {
      binding.update(0.4, true, 0, { paActive: true });
      assert.equal(binding.inspect().activeGesture, 'swallow_before_pa');
      binding.update(0.4, false, 0, { paActive: false });
      assert.equal(binding.inspect().activeGesture, 'two_finger_taps');
    } else if (id === 'CAST_Ana_Orra') {
      binding.update(0.5, true, 0, { admitted: false });
      assert.equal(binding.inspect().seated, false);
      binding.update(0.5, true, 0, { admitted: true });
      assert.equal(binding.inspect().seated, true);
      assert.equal(binding.inspect().activeGesture, 'sit_after_admission');
    } else if (id === 'CAST_Inez_Tal') {
      binding.update(0.5, true, 0, { action: 'cold_box_lift', rescued: false });
      assert.equal(binding.inspect().addressMode, 'formal');
      assert.equal(binding.parts.cold_box.visible, true);
      binding.update(0.5, true, 0, { action: 'cup_push', rescued: true });
      assert.equal(binding.inspect().addressMode, 'first_name');
      assert.equal(binding.parts.clinic_cup.visible, true);
    } else if (id === 'CAST_Oren_Saye') {
      binding.update(0.5, true, 0, { promising: true });
      assert.equal(binding.inspect().activeGesture, 'smooth_tie');
      binding.update(0.5, true, 0, { lost: true });
      assert.equal(binding.inspect().activeGesture, 'slow_release_loss');
    } else if (id === 'CAST_Min_Roe') {
      const m1 = binding.setLowDetail(false);
      assert.equal(m1, 'translucent');
      const m2 = binding.setLowDetail(true);
      assert.equal(m2, 'opaque_fallback');
    } else if (id === 'CAST_Deni_Vale') {
      binding.update(0.5, false, 0, { lighting: 'daylight' });
      const dayGlint = binding.parts.copper_stitch.material.emissiveIntensity;
      binding.update(0.5, false, 0, { lighting: 'low_light' });
      const lowGlint = binding.parts.copper_stitch.material.emissiveIntensity;
      assert.ok(lowGlint > dayGlint, 'Deni copper stitch must catch lamp light in low light');
    } else if (id === 'CAST_Nara_Pham') {
      binding.update(0.5, true, 0, { refusing: false });
      assert.equal(binding.parts.bowl.rotation.x, Math.PI);
      binding.update(0.5, true, 0, { refusing: true });
      assert.equal(binding.parts.bowl.rotation.x, 0);
    } else if (id === 'CAST_Rafi_Pell') {
      binding.update(0.5, false, 0, { loadDescending: true });
      assert.equal(binding.inspect().activeGesture, 'lock_knees');
    } else if (id === 'WITNESS_Kim_Quill') {
      binding.update(0.5, false, 0, { callingDog: true });
      assert.equal(binding.inspect().activeGesture, 'whistle_crouch_dog');
    }

    binding.dispose();
  }
});

test('district-cast animateCast exposes live performance binding and walk/talk blending', async () => {
  const { scene, animations } = await loadGlb('blender/exports/phase04/P4_Lev_Orra.glb');
  const fn = animateCast(scene, animations, { name: 'Lev_Orra' });
  assert.ok(fn.perf, 'animateCast should attach live perf handle');
  fn(0.4, false, 0.1, { mode: 'traversal', speed: 1.5 });
  assert.equal(scene.userData.castPerf.mode, 'traversal');
  assert.ok(scene.userData.castPerf.weights.walk > 0.8);
  fn.perf.dispose();
});

test('all 10 infected archetypes bind live onto real P5 GLBs with signature tells and collapse', async () => {
  const entries = Object.entries(INFECTED_PERFORMANCE_SPECS);
  assert.equal(entries.length, 10);

  for (const [idx, [kind, spec]] of entries.entries()) {
    const { scene, animations } = await loadGlb(`blender/exports/${spec.glb}`);
    assert.equal(detectInfectedKind(scene, idx), kind, `${spec.glb} archetype auto-detect mismatch`);
    const perf = dress(scene, idx);
    assert.equal(perf.kind, kind);
    for (const propName of spec.props) {
      assert.ok(perf.parts[propName], `${spec.id} ${kind} missing live prop ${propName}`);
    }

    const mixer = new T.AnimationMixer(scene);
    const walkClip = animations.find((a) => a.name.endsWith('_Walk'));
    assert.ok(walkClip, `${spec.id} missing Walk clip`);
    const c = { m: scene, mixer, action: mixer.clipAction(walkClip).play(), perf };
    const w = { x: 0, z: 0, yaw: 0, pose: 'Walk', hp: 100 };

    // Walk frames
    for (let t = 0; t < 10; t++) {
      w.z += 0.02;
      scene.position.z = -w.z;
      scene.rotation.y = Math.PI - w.yaw;
      animate(c, w, 1 / 60);
    }

    // Archetype-specific tell checks
    if (kind === 'Walker') {
      assert.equal(perf.parts.grit_crescent.visible, true);
    } else if (kind === 'Brute') {
      w.last = 'contact';
      w.stun = 10;
      animate(c, w, 1 / 60);
      assert.equal(scene.userData.infectedPerf.phaseState, 'one_knee_drop');
    } else if (kind === 'Wader') {
      assert.equal(perf.hemBones.length, 3, 'Wader hem must float on 3 bones');
      assert.ok(Math.abs(perf.hemBones[0].rotation.x) + Math.abs(perf.hemBones[2].rotation.x) > 0);
    } else if (kind === 'Sleeper') {
      w.awake = false;
      w.windup = 54;
      animate(c, w, 1 / 60);
      assert.equal(scene.userData.infectedPerf.phaseState, 'wake_sequence');
    } else if (kind === 'Clinger') {
      w.tell = 'shadow';
      w.windup = 40;
      animate(c, w, 1 / 60);
      assert.equal(scene.userData.infectedPerf.shadowScale, 1.85);
    } else if (kind === 'BellCarrier') {
      w.disabled = false;
      animate(c, w, 1 / 60);
      assert.equal(perf.chimeStrips.every((s) => s.visible), true);
      assert.equal(perf.parts.broken_quiet_strap.visible, false);
      w.disabled = true;
      animate(c, w, 1 / 60);
      assert.equal(perf.chimeStrips.every((s) => !s.visible), true);
      assert.equal(perf.parts.broken_quiet_strap.visible, true);
      assert.equal(scene.userData.infectedPerf.phaseState, 'quiet_broken_strap');
    } else if (kind === 'Shadow') {
      w.windup = 30;
      animate(c, w, 1 / 60);
      assert.equal(scene.userData.infectedPerf.phaseState, 'elbows_before_spring');
    }

    // Ragdoll death settles cleanly
    w.hp = 0;
    for (let t = 0; t < 480; t++) animate(c, w, 1 / 60);
    assert.equal(c.body?.asleep, true, `${spec.id} ragdoll did not settle`);
  }
});
