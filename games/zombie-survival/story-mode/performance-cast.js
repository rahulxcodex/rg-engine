import * as T from 'three';

// Live performance specifications for all 20 named cast bodies (9 CAST + 11 WITNESS).
// Matches games/zombie-survival/story-mode/plan/Second-Bell-Field-Inventory.md verbatim.
export const CAST_PERFORMANCE_SPECS = Object.freeze({
  CAST_Lev_Orra: {
    glb: 'P4_Lev_Orra.glb', heightCm: 179, role: 'principal', district: 'I1',
    brief: 'stooped, narrow jaw, dark stubble. Green rolled overshirt and split cuff. Add sliver, badge clip and two finger taps. Swallow before the PA speaks.',
    glbMeshes: ['P4_Lev_Orra_Badge', 'P4_Lev_Orra_Belt', 'P4_Lev_Orra_PouchL', 'P4_Lev_Orra_PouchR'],
    props: ['sliver', 'badge_clip', 'split_cuff'],
    gestures: ['swallow_before_pa', 'two_finger_taps'],
    posture: { spinePitch: 0.11 },
  },
  CAST_Ana_Orra: {
    glb: 'P4_Ana_Orra.glb', heightCm: 173, role: 'principal', district: 'D4',
    brief: 'squared shoulders, short windblown hair. Orange ear cups on belt, scuffed boots. Pull a half-token from collar. Sit only after public admission.',
    glbMeshes: ['P4_Ana_Orra_Belt', 'P4_Ana_Orra_EarCupL', 'P4_Ana_Orra_EarCupR', 'P4_Ana_Orra_PouchL', 'P4_Ana_Orra_PouchR'],
    props: ['half_token', 'collar_tether'],
    gestures: ['pull_half_token', 'sit_after_admission'],
    posture: { spinePitch: -0.02, shoulderRoll: 0.05 },
  },
  CAST_Inez_Tal: {
    glb: 'P4_Inez.glb', heightCm: 161, role: 'principal', district: 'I1',
    brief: 'chin forward, graying braid. Paper clip at pale blue elbow. Separate cuff pinch, cup push and cold box lift. Change to first names after rescue.',
    glbMeshes: ['P4_Inez_Badge', 'P4_Inez_PaperClip', 'P4_Inez_Scarf'],
    props: ['clinic_cup', 'cold_box', 'elbow_clip_marker'],
    gestures: ['cuff_pinch', 'cup_push', 'cold_box_lift'],
    posture: { neckPitch: 0.08 },
  },
  CAST_Oren_Saye: {
    glb: 'P4_Oren_Saye.glb', heightCm: 183, role: 'principal', district: 'F1',
    brief: 'heavy lids, tucked chin. Old plum tie on gray thermals. Smooth tie before making a promise. Press seal with both hands and release slowly on loss.',
    glbMeshes: ['P4_Oren_Saye_Badge', 'P4_Oren_Saye_Tie'],
    props: ['wax_seal', 'plum_tie_pin'],
    gestures: ['smooth_tie', 'press_seal', 'slow_release_loss'],
    posture: { neckPitch: 0.1 },
  },
  CAST_Bo_Ender: {
    glb: 'P4_Bo_Ender.glb', heightCm: 168, role: 'principal', district: 'K1',
    brief: 'broad cheekbones, cap pushed up. Cut left glove thumb, high brass coat buttons. Check brake clearance with bare thumb, punch then count.',
    glbMeshes: ['P4_Bo_Ender_Badge', 'P4_Bo_Ender_Belt', 'P4_Bo_Ender_CapPeak', 'P4_Bo_Ender_HatDome'],
    props: ['bare_thumb_marker', 'brass_buttons', 'ticket_punch'],
    gestures: ['brake_check', 'punch_then_count'],
    posture: { spinePitch: 0.02 },
  },
  CAST_Min_Roe: {
    glb: 'P4_Min_Roe.glb', heightCm: 166, role: 'principal', district: 'G1',
    brief: 'level gaze behind round blue lenses. Make lenses translucent with an opaque low-detail fallback. Two pencils tuck behind ears. Unplug with one hand while shielding notes.',
    glbMeshes: ['P4_Min_Roe_Badge', 'P4_Min_Roe_GlassLens_L', 'P4_Min_Roe_GlassLens_R', 'P4_Min_Roe_GlassRim_L', 'P4_Min_Roe_GlassRim_R'],
    props: ['pencil_ear_l', 'pencil_ear_r', 'patch_plug', 'notes_pad'],
    gestures: ['unplug_shield_notes'],
    lensFallbackMaterial: 'M_P4_Min_Roe_Lens',
    posture: { neckPitch: 0.0 },
  },
  CAST_Deni_Vale: {
    glb: 'P4_Deni.glb', heightCm: 175, role: 'principal', district: 'I4',
    brief: 'long nose, bent cap with copper stitching. Stitch repair catches lamp light. Tip head toward receiver, hang slack wire over wrist, rub crown.',
    glbMeshes: ['P4_Deni_Belt', 'P4_Deni_CapPeak', 'P4_Deni_HatDome', 'P4_Deni_Vest'],
    props: ['copper_stitch', 'slack_wire'],
    gestures: ['tip_head_receiver', 'hang_slack_wire', 'rub_crown'],
    posture: { neckRoll: 0.07 },
  },
  CAST_Nara_Pham: {
    glb: 'P4_Nara_Pham.glb', heightCm: 171, role: 'principal', district: 'J1',
    brief: 'sturdy stance, tied dark curls. Flour crescents on forearms and orange apron hem. Spoon taps rim once. Turn empty bowl over when refusing.',
    glbMeshes: ['P4_Nara_Pham_Apron'],
    props: ['flour_crescent_l', 'flour_crescent_r', 'apron_flour_hem', 'spoon', 'bowl'],
    gestures: ['spoon_tap_rim', 'turn_bowl_over'],
    posture: { spinePitch: -0.01 },
  },
  CAST_Rafi_Pell: {
    glb: 'P4_Rafi_Pell.glb', heightCm: 181, role: 'principal', district: 'D1',
    brief: 'uneven rain hood, one fogged lens. Slate notebook with elastic. Draw slope in air with index finger, lock knees as weight descends.',
    glbMeshes: ['P4_Rafi_Pell_CapPeak', 'P4_Rafi_Pell_GlassLens_L', 'P4_Rafi_Pell_GlassLens_R', 'P4_Rafi_Pell_HatDome', 'P4_Rafi_Pell_Radio'],
    props: ['slate_notebook', 'notebook_elastic', 'fogged_lens_overlay'],
    gestures: ['draw_slope_air', 'lock_knees'],
    posture: { spinePitch: 0.03 },
  },
  WITNESS_Ota_Fen: {
    glb: 'P4_Ota_Fen.glb', heightCm: 177, role: 'witness', district: 'L1',
    brief: 'bent cork cap, salt beard, tar hem. Tie rope with thumb loop, check twice and brace oar against hip.',
    glbMeshes: ['P4_Ota_Fen_Belt', 'P4_Ota_Fen_CapPeak', 'P4_Ota_Fen_HatDome'],
    props: ['rope_loop', 'oar', 'tar_hem'],
    gestures: ['tie_rope_thumb_loop', 'check_twice', 'brace_oar_hip'],
    posture: { spinePitch: 0.04 },
  },
  WITNESS_Bela_Ilyan: {
    glb: 'P4_Bela_Ilyan.glb', heightCm: 174, role: 'witness', district: 'H2',
    brief: 'hard center part, white collar with soot crescent. Fold winding rag into pocket, set copper saint upright.',
    glbMeshes: ['P4_Bela_Ilyan_Badge', 'P4_Bela_Ilyan_Scarf'],
    props: ['soot_crescent', 'winding_rag', 'copper_saint'],
    gestures: ['fold_rag_pocket', 'set_saint_upright'],
    posture: { spinePitch: 0.0 },
  },
  WITNESS_Kim_Quill: {
    glb: 'P4_Kim_Quill.glb', heightCm: 163, role: 'witness', district: 'E1',
    brief: 'blunt fringe, lemon vest, graph pad with missing corner. Sketch with pencil side, whistle then crouch for dog.',
    glbMeshes: ['P4_Kim_Quill_Belt', 'P4_Kim_Quill_Vest'],
    props: ['graph_pad', 'pencil_side'],
    gestures: ['sketch_pencil_side', 'whistle_crouch_dog'],
    posture: { spinePitch: 0.03 },
  },
  WITNESS_Sal_Mendel: {
    glb: 'P4_Sal_Mendel.glb', heightCm: 180, role: 'witness', district: 'B3',
    brief: 'thin spectacles, padded amber headphones. Keep reel upright between palms. Hover finger over red key awaiting consent.',
    glbMeshes: ['P4_Sal_Mendel_GlassLens_L', 'P4_Sal_Mendel_GlassLens_R', 'P4_Sal_Mendel_Headphone_1', 'P4_Sal_Mendel_Headphone_-1'],
    props: ['tape_reel', 'red_key_cue'],
    gestures: ['hold_reel_upright', 'hover_red_key'],
    posture: { neckPitch: 0.04 },
  },
  WITNESS_Pavel_Din: {
    glb: 'P4_Pavel_Din.glb', heightCm: 169, role: 'witness', district: 'F2',
    brief: 'silver brows, date ink on left hand. Retract stamp before wet ink, offer statement through slot.',
    glbMeshes: ['P4_Pavel_Din_Badge', 'P4_Pavel_Din_Tie'],
    props: ['date_ink_mark', 'stamp', 'statement_sheet'],
    gestures: ['retract_stamp', 'offer_statement_slot'],
    posture: { spinePitch: 0.05 },
  },
  WITNESS_Mira_Kale: {
    glb: 'P4_Mira_Kale.glb', heightCm: 176, role: 'witness', district: 'K4',
    brief: 'high bun, red scarf tucked in. Loop flags at wrists. Lift shoulders with wheezing laugh and teach stop with palms still.',
    glbMeshes: ['P4_Mira_Kale_Belt', 'P4_Mira_Kale_Scarf'],
    props: ['flag_l', 'flag_r'],
    gestures: ['wheezing_laugh_shoulders', 'teach_stop_palms_still'],
    posture: { spinePitch: 0.0 },
  },
  WITNESS_Yara_Severn: {
    glb: 'P4_Yara_Severn.glb', heightCm: 178, role: 'witness', district: 'L2',
    brief: 'tall black choir collar and worn gold braid. Brace packet against ribs and inspect wax edge against light.',
    glbMeshes: ['P4_Yara_Severn_Badge', 'P4_Yara_Severn_Scarf'],
    props: ['gold_braid', 'wax_packet'],
    gestures: ['brace_packet_ribs', 'inspect_wax_light'],
    posture: { spinePitch: -0.02 },
  },
  WITNESS_Vik_Leto: {
    glb: 'P4_Vik_Leto.glb', heightCm: 172, role: 'witness', district: 'H1',
    brief: 'ruddy cheeks, rolled coveralls and dented blue tin. Count envelopes under lid. Offer cup before terms.',
    glbMeshes: ['P4_Vik_Leto_Belt', 'P4_Vik_Leto_Radio'],
    props: ['blue_tin', 'tin_cup'],
    gestures: ['count_envelopes', 'offer_cup'],
    posture: { spinePitch: 0.02 },
  },
  WITNESS_Eda_Noll: {
    glb: 'P4_Eda_Noll.glb', heightCm: 158, role: 'witness', district: 'G3',
    brief: 'swept silver hair, hotel key braid and flat shoes. Look at shoes before faces. Trace a room number upside down.',
    glbMeshes: ['P4_Eda_Noll_Scarf'],
    props: ['key_braid', 'room_trace_marker'],
    gestures: ['look_shoes_first', 'trace_number_upside_down'],
    posture: { neckPitch: 0.06 },
  },
  WITNESS_Yun_Bale: {
    glb: 'P4_Yun_Bale.glb', heightCm: 167, role: 'witness', district: 'E2',
    brief: 'patchy chin, split yellow tape on knee. Carry two sticks at different angles, sight one eye down lengths and mark load.',
    glbMeshes: ['P4_Yun_Bale_Badge', 'P4_Yun_Bale_Belt'],
    props: ['yellow_knee_tape', 'range_stick_l', 'range_stick_r'],
    gestures: ['sight_sticks', 'mark_load'],
    posture: { spinePitch: 0.04 },
  },
  WITNESS_Tavi_Moss: {
    glb: 'P4_Tavi_Moss.glb', heightCm: 164, role: 'witness', district: 'A3',
    brief: 'broad mittens, flag-cloth scarf, patched knees. Pin curtain with teeth, tuck bed edge and test draft.',
    glbMeshes: ['P4_Tavi_Moss_Apron', 'P4_Tavi_Moss_Scarf'],
    props: ['mitten_l', 'mitten_r', 'curtain_pin', 'knee_patch_l', 'knee_patch_r'],
    gestures: ['pin_curtain_teeth', 'tuck_bed_edge', 'test_draft'],
    posture: { spinePitch: 0.03 },
  },
});

export const LIGHTING_PROFILES = Object.freeze({
  daylight: { keyIntensity: 2.2, fillIntensity: 0.9, rimIntensity: 0.65, envIntensity: 0.85, copperGlint: 0.25 },
  low_light: { keyIntensity: 0.55, fillIntensity: 0.28, rimIntensity: 1.05, envIntensity: 0.22, copperGlint: 0.95 },
  close_conversation: { keyIntensity: 1.65, fillIntensity: 0.72, rimIntensity: 0.85, envIntensity: 0.55, copperGlint: 0.55 },
});

function makePart(name, geometry, color, options = {}) {
  const mat = new T.MeshStandardMaterial({
    color,
    roughness: options.roughness ?? 0.65,
    metalness: options.metalness ?? 0.0,
    emissive: options.emissive ?? 0x000000,
    emissiveIntensity: options.emissiveIntensity ?? 0,
    transparent: options.transparent ?? false,
    opacity: options.opacity ?? 1,
    side: options.doubleSided ? T.DoubleSide : T.FrontSide,
  });
  const mesh = new T.Mesh(geometry, mat);
  mesh.name = `perf_${name}`;
  if (options.scale) mesh.scale.set(...options.scale);
  return mesh;
}

function attachToBone(model, boneName, part, relOffset = [0, 0, 0], worldRot = null) {
  model.updateMatrixWorld(true);
  const bone = model.getObjectByName(boneName);
  const anchor = bone ? bone.getWorldPosition(new T.Vector3()) : new T.Vector3();
  const rootPos = model.getWorldPosition(new T.Vector3());
  part.position.set(
    anchor.x - rootPos.x + relOffset[0],
    anchor.y - rootPos.y + relOffset[1],
    anchor.z - rootPos.z + relOffset[2],
  );
  if (worldRot) part.rotation.set(...worldRot);
  model.add(part);
  model.updateMatrixWorld(true);
  if (bone) bone.attach(part);
  return part;
}

function buildCastProps(model, id) {
  const parts = {};
  const add = (propName, boneName, geo, color, opts = {}) => {
    const mesh = makePart(`${id}_${propName}`, geo, color, opts);
    attachToBone(model, boneName, mesh, opts.pos ?? [0, 0, 0], opts.rot ?? null);
    parts[propName] = mesh;
    return mesh;
  };

  switch (id) {
    case 'CAST_Lev_Orra':
      add('sliver', 'hand_r', new T.OctahedronGeometry(0.014, 0), 0x203542, { pos: [0, -0.02, 0.03], emissive: 0xc98b34, emissiveIntensity: 0.65, metalness: 0.5, roughness: 0.28 });
      add('badge_clip', 'spine_03', new T.BoxGeometry(0.018, 0.04, 0.012), 0xc8ced2, { pos: [0.09, 0.21, 0.105], metalness: 0.85, roughness: 0.3 });
      add('split_cuff', 'lowerarm_l', new T.CylinderGeometry(0.042, 0.04, 0.035, 12, 1, true), 0x3b5842, { pos: [0.09, -0.09, 0.13], rot: [0.55, 0.35, -0.6], roughness: 0.88, doubleSided: true });
      break;
    case 'CAST_Ana_Orra':
      add('half_token', 'hand_r', new T.CylinderGeometry(0.024, 0.024, 0.005, 16, 1, false, 0, Math.PI), 0xc99c4c, { pos: [0, -0.01, 0.03], metalness: 0.82, roughness: 0.32 });
      add('collar_tether', 'spine_03', new T.TorusGeometry(0.068, 0.004, 6, 18, Math.PI), 0x4b4438, { pos: [0, 0.29, 0.05], rot: [Math.PI * 0.42, 0, 0] });
      break;
    case 'CAST_Inez_Tal':
      add('clinic_cup', 'hand_r', new T.CylinderGeometry(0.036, 0.03, 0.082, 12), 0xdad5c7, { pos: [0.0, -0.03, 0.025], roughness: 0.45 });
      add('cold_box', 'hand_l', new T.BoxGeometry(0.22, 0.14, 0.16), 0x89b3c6, { pos: [-0.02, -0.04, 0.08], roughness: 0.38 });
      parts.cold_box.visible = false;
      add('elbow_clip_marker', 'lowerarm_l', new T.TorusGeometry(0.012, 0.0025, 6, 12), 0xd2d6d8, { pos: [0.02, -0.01, 0.035], metalness: 0.9, roughness: 0.25 });
      break;
    case 'CAST_Oren_Saye':
      add('wax_seal', 'hand_r', new T.CylinderGeometry(0.026, 0.028, 0.014, 14), 0x8f242c, { pos: [0, -0.02, 0.03], roughness: 0.42 });
      add('plum_tie_pin', 'spine_03', new T.BoxGeometry(0.034, 0.006, 0.008), 0x9b8250, { pos: [0, 0.19, 0.125], metalness: 0.8, roughness: 0.35 });
      break;
    case 'CAST_Bo_Ender':
      add('bare_thumb_marker', 'thumb_02_l', new T.SphereGeometry(0.011, 8, 6), 0xc59a7a, { pos: [0, 0, 0], roughness: 0.72 });
      add('brass_buttons', 'spine_03', new T.CylinderGeometry(0.01, 0.01, 0.008, 10), 0xc9a043, { pos: [0.04, 0.2, 0.125], rot: [Math.PI / 2, 0, 0], metalness: 0.88, roughness: 0.28 });
      add('ticket_punch', 'hand_r', new T.BoxGeometry(0.028, 0.095, 0.022), 0x454a50, { pos: [0, -0.03, 0.025], metalness: 0.75, roughness: 0.38 });
      break;
    case 'CAST_Min_Roe':
      add('pencil_ear_l', 'head', new T.CylinderGeometry(0.0038, 0.0038, 0.12, 8), 0xdcb442, { pos: [-0.072, 0.055, -0.008], rot: [Math.PI * 0.44, 0.08, 0] });
      add('pencil_ear_r', 'head', new T.CylinderGeometry(0.0038, 0.0038, 0.12, 8), 0xd06a3e, { pos: [0.072, 0.055, -0.008], rot: [Math.PI * 0.44, -0.08, 0] });
      add('patch_plug', 'hand_r', new T.CylinderGeometry(0.009, 0.009, 0.05, 8), 0x2a2d30, { pos: [0, -0.02, 0.025], metalness: 0.6 });
      add('notes_pad', 'hand_l', new T.BoxGeometry(0.11, 0.15, 0.012), 0xede6d1, { pos: [0, -0.03, 0.03], roughness: 0.85 });
      break;
    case 'CAST_Deni_Vale':
      add('copper_stitch', 'head', new T.BoxGeometry(0.056, 0.006, 0.01), 0xdc843c, { pos: [0.028, 0.135, 0.092], metalness: 0.85, roughness: 0.25, emissive: 0xc26e28, emissiveIntensity: 0.35 });
      add('slack_wire', 'lowerarm_l', new T.TorusGeometry(0.052, 0.005, 6, 16), 0x3b4046, { pos: [0.08, -0.07, 0.11], rot: [Math.PI * 0.4, 0, 0] });
      break;
    case 'CAST_Nara_Pham':
      add('flour_crescent_l', 'lowerarm_l', new T.CylinderGeometry(0.042, 0.04, 0.042, 10, 1, true, 0, Math.PI), 0xede7d9, { pos: [0.05, -0.04, 0.06], roughness: 0.96, doubleSided: true });
      add('flour_crescent_r', 'lowerarm_r', new T.CylinderGeometry(0.042, 0.04, 0.042, 10, 1, true, 0, Math.PI), 0xede7d9, { pos: [-0.05, -0.04, 0.06], roughness: 0.96, doubleSided: true });
      add('apron_flour_hem', 'pelvis', new T.BoxGeometry(0.24, 0.04, 0.01), 0xede7d9, { pos: [0, -0.32, 0.12], roughness: 0.96 });
      add('spoon', 'hand_r', new T.BoxGeometry(0.016, 0.2, 0.01), 0xb78d5c, { pos: [0, -0.03, 0.03], roughness: 0.7 });
      add('bowl', 'hand_l', new T.SphereGeometry(0.072, 12, 8, 0, Math.PI * 2, 0, Math.PI * 0.55), 0xc97b42, { pos: [0, -0.04, 0.04], rot: [Math.PI, 0, 0], roughness: 0.55, doubleSided: true });
      break;
    case 'CAST_Rafi_Pell':
      add('slate_notebook', 'hand_l', new T.BoxGeometry(0.11, 0.16, 0.014), 0x394047, { pos: [0, -0.03, 0.03], roughness: 0.8 });
      add('notebook_elastic', 'hand_l', new T.BoxGeometry(0.114, 0.01, 0.018), 0xd17e3c, { pos: [0, -0.03, 0.03], roughness: 0.7 });
      add('fogged_lens_overlay', 'head', new T.CircleGeometry(0.022, 12), 0xd8e0e6, { pos: [0.032, 0.055, 0.105], transparent: true, opacity: 0.62, roughness: 0.9, doubleSided: true });
      break;
    case 'WITNESS_Ota_Fen':
      add('rope_loop', 'hand_l', new T.TorusGeometry(0.048, 0.008, 6, 16), 0x9c8660, { pos: [0, -0.02, 0.03], roughness: 0.92 });
      add('oar', 'pelvis', new T.BoxGeometry(0.03, 1.32, 0.02), 0x6f5538, { pos: [0.22, 0.05, 0.02], rot: [0.08, 0, -0.08], roughness: 0.78 });
      add('tar_hem', 'pelvis', new T.CylinderGeometry(0.18, 0.2, 0.06, 14, 1, true), 0x22201d, { pos: [0, -0.44, 0], roughness: 0.42, doubleSided: true });
      break;
    case 'WITNESS_Bela_Ilyan':
      add('soot_crescent', 'neck_01', new T.TorusGeometry(0.066, 0.008, 6, 12, Math.PI * 0.7), 0x252527, { pos: [0, 0.0, 0.03], rot: [Math.PI / 2, 0, -0.6], roughness: 0.95 });
      add('winding_rag', 'hand_l', new T.BoxGeometry(0.075, 0.03, 0.05), 0x9a8f7c, { pos: [0, -0.02, 0.025], roughness: 0.92 });
      add('copper_saint', 'hand_r', new T.CylinderGeometry(0.012, 0.016, 0.08, 10), 0xc47d48, { pos: [0, -0.02, 0.025], metalness: 0.78, roughness: 0.34 });
      break;
    case 'WITNESS_Kim_Quill':
      add('graph_pad', 'hand_l', new T.BoxGeometry(0.12, 0.145, 0.01), 0xebe6cf, { pos: [0, -0.03, 0.03], roughness: 0.88 });
      add('pencil_side', 'hand_r', new T.CylinderGeometry(0.004, 0.004, 0.13, 8), 0xd4b144, { pos: [0, -0.02, 0.02], rot: [0, 0, Math.PI * 0.38] });
      break;
    case 'WITNESS_Sal_Mendel':
      add('tape_reel', 'spine_03', new T.CylinderGeometry(0.082, 0.082, 0.016, 20), 0x423d38, { pos: [0, 0.12, 0.16], rot: [Math.PI / 2, 0, 0], metalness: 0.45, roughness: 0.4 });
      add('red_key_cue', 'hand_r', new T.BoxGeometry(0.02, 0.014, 0.024), 0xc9352b, { pos: [0, -0.02, 0.04], emissive: 0x5c100c, emissiveIntensity: 0.35 });
      break;
    case 'WITNESS_Pavel_Din':
      add('date_ink_mark', 'hand_l', new T.BoxGeometry(0.028, 0.016, 0.01), 0x263f7a, { pos: [0, 0.0, 0.018], roughness: 0.7 });
      add('stamp', 'hand_r', new T.CylinderGeometry(0.016, 0.022, 0.068, 10), 0x5a4636, { pos: [0, -0.02, 0.025], roughness: 0.6 });
      add('statement_sheet', 'hand_l', new T.BoxGeometry(0.14, 0.19, 0.004), 0xf0eadb, { pos: [0, -0.04, 0.04], roughness: 0.85 });
      break;
    case 'WITNESS_Mira_Kale':
      add('flag_l', 'lowerarm_l', new T.BoxGeometry(0.015, 0.18, 0.12), 0xd13e2c, { pos: [0.06, -0.08, 0.09], roughness: 0.82 });
      add('flag_r', 'lowerarm_r', new T.BoxGeometry(0.015, 0.18, 0.12), 0xe2bc3c, { pos: [-0.06, -0.08, 0.09], roughness: 0.82 });
      break;
    case 'WITNESS_Yara_Severn':
      add('gold_braid', 'neck_01', new T.TorusGeometry(0.08, 0.006, 6, 16, Math.PI * 1.1), 0xc7a34b, { pos: [0, -0.01, 0.02], rot: [Math.PI / 2, 0, -0.2], metalness: 0.7, roughness: 0.4 });
      add('wax_packet', 'hand_r', new T.BoxGeometry(0.1, 0.12, 0.022), 0xd9cbb2, { pos: [0, -0.02, 0.04], roughness: 0.8 });
      break;
    case 'WITNESS_Vik_Leto':
      add('blue_tin', 'hand_l', new T.BoxGeometry(0.14, 0.065, 0.095), 0x3b638a, { pos: [0, -0.03, 0.04], metalness: 0.55, roughness: 0.42 });
      add('tin_cup', 'hand_r', new T.CylinderGeometry(0.036, 0.033, 0.075, 12), 0x8d9aa3, { pos: [0, -0.03, 0.03], metalness: 0.78, roughness: 0.36 });
      break;
    case 'WITNESS_Eda_Noll':
      add('key_braid', 'pelvis', new T.BoxGeometry(0.018, 0.16, 0.012), 0xb8964e, { pos: [-0.14, -0.06, 0.04], metalness: 0.82, roughness: 0.32 });
      add('room_trace_marker', 'index_01_r', new T.SphereGeometry(0.008, 6, 6), 0xe6d3a0, { pos: [0, 0, 0.02] });
      break;
    case 'WITNESS_Yun_Bale':
      add('yellow_knee_tape', 'calf_r', new T.CylinderGeometry(0.055, 0.052, 0.045, 10, 1, true), 0xe0bd35, { pos: [0, 0.02, 0], roughness: 0.75, doubleSided: true });
      add('range_stick_l', 'hand_l', new T.CylinderGeometry(0.01, 0.01, 1.1, 8), 0xdfbe3a, { pos: [0, 0.05, 0], rot: [0.16, 0, -0.14] });
      add('range_stick_r', 'hand_r', new T.CylinderGeometry(0.01, 0.01, 1.1, 8), 0x26292c, { pos: [0, 0.05, 0], rot: [-0.12, 0, 0.18] });
      break;
    case 'WITNESS_Tavi_Moss':
      add('mitten_l', 'hand_l', new T.SphereGeometry(0.048, 8, 8), 0x7c5a46, { pos: [0, -0.01, 0.01], scale: [1, 1.2, 0.8], roughness: 0.92 });
      add('mitten_r', 'hand_r', new T.SphereGeometry(0.048, 8, 8), 0x7c5a46, { pos: [0, -0.01, 0.01], scale: [1, 1.2, 0.8], roughness: 0.92 });
      add('curtain_pin', 'head', new T.BoxGeometry(0.014, 0.042, 0.008), 0xcad0d2, { pos: [0, -0.05, 0.11], metalness: 0.85, roughness: 0.3 });
      add('knee_patch_l', 'calf_l', new T.BoxGeometry(0.068, 0.08, 0.016), 0x8f7455, { pos: [0, 0.02, 0.055], roughness: 0.9 });
      add('knee_patch_r', 'calf_r', new T.BoxGeometry(0.068, 0.08, 0.016), 0x8f7455, { pos: [0, 0.02, 0.055], roughness: 0.9 });
      break;
    default:
      break;
  }
  return parts;
}

export function resolveCastId(nameOrId) {
  if (CAST_PERFORMANCE_SPECS[nameOrId]) return nameOrId;
  const hit = Object.entries(CAST_PERFORMANCE_SPECS).find(([id, spec]) =>
    spec.glb === `P4_${nameOrId}.glb` ||
    spec.glb === nameOrId ||
    id.endsWith(`_${nameOrId}`)
  );
  return hit?.[0] ?? null;
}

export function applyLensFallback(model, id, lowDetail = false) {
  const spec = CAST_PERFORMANCE_SPECS[id];
  if (!spec?.lensFallbackMaterial) return null;
  let mode = null;
  model.traverse((node) => {
    if (!node.isMesh || !node.material) return;
    const mats = Array.isArray(node.material) ? node.material : [node.material];
    for (const mat of mats) {
      if (mat.name === spec.lensFallbackMaterial) {
        if (lowDetail) {
          mat.transparent = false;
          mat.opacity = 1.0;
          mat.roughness = 0.42;
          mat.depthWrite = true;
          mode = 'opaque_fallback';
        } else {
          mat.transparent = true;
          mat.opacity = 0.45;
          mat.roughness = 0.08;
          mat.depthWrite = false;
          mode = 'translucent';
        }
        mat.needsUpdate = true;
      }
    }
  });
  return mode;
}

export function bindCastPerformance(model, idOrName, clips = [], options = {}) {
  const id = resolveCastId(idOrName);
  const spec = CAST_PERFORMANCE_SPECS[id];
  if (!spec) throw new Error(`Unknown cast performance ID: ${idOrName}`);

  const mixer = new T.AnimationMixer(model);
  const findAction = (suffix) => {
    const clip = clips.find((c) => c.name.endsWith(suffix));
    return clip ? mixer.clipAction(clip).play() : null;
  };
  const idle = findAction('_Idle');
  const walk = findAction('_Walk');
  const talk = findAction('_Talk_Gesture');

  const parts = buildCastProps(model, id);
  const bones = {};
  for (const bName of [
    'pelvis', 'spine_01', 'spine_02', 'spine_03', 'neck_01', 'head',
    'clavicle_l', 'clavicle_r', 'upperarm_l', 'upperarm_r',
    'lowerarm_l', 'lowerarm_r', 'hand_l', 'hand_r',
    'index_01_r', 'middle_01_r', 'thigh_l', 'thigh_r', 'calf_l', 'calf_r',
  ]) {
    const b = model.getObjectByName(bName);
    if (b) bones[bName] = { node: b, restQ: b.quaternion.clone(), restP: b.position.clone() };
  }

  let lensMode = applyLensFallback(model, id, !!options.lowDetail);
  const tmpQ = new T.Quaternion();
  const invParentQ = new T.Quaternion();
  const parentWorldQ = new T.Quaternion();
  const axisX = new T.Vector3(1, 0, 0);
  const axisY = new T.Vector3(0, 1, 0);
  const axisZ = new T.Vector3(0, 0, 1);

  const state = {
    id,
    mode: options.mode ?? 'conversation',
    lighting: options.lighting ?? 'daylight',
    lowDetail: !!options.lowDetail,
    lensMode,
    activeGesture: spec.gestures[0] ?? 'idle',
    addressMode: id === 'CAST_Inez_Tal' ? 'formal' : 'default',
    seated: false,
    weights: { idle: 1, walk: 0, talk: 0 },
  };

  function rotateBone(bName, rx = 0, ry = 0, rz = 0) {
    const entry = bones[bName];
    if (!entry) return;
    if (rx) entry.node.quaternion.multiply(tmpQ.setFromAxisAngle(axisX, rx));
    if (ry) entry.node.quaternion.multiply(tmpQ.setFromAxisAngle(axisY, ry));
    if (rz) entry.node.quaternion.multiply(tmpQ.setFromAxisAngle(axisZ, rz));
  }

  function rotateBoneModelAxis(bName, worldAxis, angle) {
    const entry = bones[bName];
    if (!entry || !angle) return;
    entry.node.parent?.getWorldQuaternion(parentWorldQ);
    invParentQ.copy(parentWorldQ).invert();
    const localAxis = worldAxis.clone().applyQuaternion(invParentQ).normalize();
    entry.node.quaternion.premultiply(tmpQ.setFromAxisAngle(localAxis, angle));
  }

  function shiftPelvisY(deltaY) {
    const p = bones.pelvis?.node;
    if (!p) return;
    model.updateMatrixWorld(true);
    const wp = p.getWorldPosition(new T.Vector3());
    wp.y += deltaY;
    p.position.copy(p.parent.worldToLocal(wp));
  }

  function restoreRests() {
    for (const entry of Object.values(bones)) {
      entry.node.quaternion.copy(entry.restQ);
      entry.node.position.copy(entry.restP);
    }
  }

  const update = (seconds, speaking = false, look = 0, perfState = {}) => {
    const mode = perfState.mode ?? (perfState.speed > 0.15 ? 'traversal' : speaking ? 'conversation' : 'idle');
    const lighting = perfState.lighting ?? (perfState.lowLight ? 'low_light' : mode === 'conversation' ? 'close_conversation' : 'daylight');
    const profile = LIGHTING_PROFILES[lighting] ?? LIGHTING_PROFILES.daylight;
    const lowDetail = perfState.lowDetail ?? state.lowDetail;

    if (lowDetail !== state.lowDetail) {
      state.lowDetail = lowDetail;
      state.lensMode = applyLensFallback(model, id, lowDetail);
    }

    const wWalk = mode === 'traversal' ? 0.92 : 0;
    const wTalk = speaking || mode === 'conversation' ? (speaking ? 0.88 : 0.35) : 0;
    const wIdle = Math.max(0, 1 - Math.max(wWalk, wTalk));
    if (idle) idle.setEffectiveWeight(wIdle);
    if (walk) walk.setEffectiveWeight(wWalk);
    if (talk) talk.setEffectiveWeight(wTalk);
    state.weights = { idle: Number(wIdle.toFixed(2)), walk: Number(wWalk.toFixed(2)), talk: Number(wTalk.toFixed(2)) };
    state.mode = mode;
    state.lighting = lighting;

    restoreRests();
    mixer.setTime(seconds);
    for (const entry of Object.values(bones)) {
      entry.restQ.copy(entry.node.quaternion);
      entry.restP.copy(entry.node.position);
    }

    // Apply baseline character posture & clamped gaze
    if (spec.posture?.spinePitch) rotateBone('spine_02', spec.posture.spinePitch);
    if (spec.posture?.neckPitch) rotateBone('neck_01', spec.posture.neckPitch);
    if (spec.posture?.neckRoll) rotateBone('neck_01', 0, 0, spec.posture.neckRoll);
    rotateBone('head', 0, Math.max(-0.4, Math.min(0.4, look)));

    const phase = seconds * Math.PI * 2;
    let activeGesture = spec.gestures[0] ?? 'idle';
    state.seated = false;

    // Character-specific signature performances
    switch (id) {
      case 'CAST_Lev_Orra': {
        if (perfState.paActive) {
          activeGesture = 'swallow_before_pa';
          rotateBone('neck_01', 0.14 * Math.max(0, Math.sin(phase * 1.4)));
          rotateBone('head', -0.06 * Math.max(0, Math.sin(phase * 1.4)));
        } else {
          activeGesture = 'two_finger_taps';
          const tap = Math.sin(phase * 2.2) > 0.45 ? 0.35 : 0;
          rotateBone('index_01_r', tap);
          rotateBone('middle_01_r', tap * 0.9);
        }
        break;
      }
      case 'CAST_Ana_Orra': {
        if (perfState.admitted) {
          activeGesture = 'sit_after_admission';
          state.seated = true;
          shiftPelvisY(-0.34);
          model.updateMatrixWorld(true);
          rotateBoneModelAxis('thigh_l', axisX, -1.25);
          rotateBoneModelAxis('thigh_r', axisX, -1.25);
          model.updateMatrixWorld(true);
          rotateBoneModelAxis('calf_l', axisX, 1.32);
          rotateBoneModelAxis('calf_r', axisX, 1.32);
        } else {
          activeGesture = 'pull_half_token';
          const pull = 0.5 + 0.5 * Math.sin(phase * 0.45);
          rotateBone('upperarm_r', -0.35 * pull, 0, -0.22 * pull);
          rotateBone('lowerarm_r', -0.55 * pull);
        }
        break;
      }
      case 'CAST_Inez_Tal': {
        state.addressMode = perfState.rescued ? 'first_name' : 'formal';
        const step = perfState.action ?? spec.gestures[Math.floor(seconds * 0.5) % 3];
        activeGesture = step;
        parts.cold_box.visible = step === 'cold_box_lift';
        parts.clinic_cup.visible = step === 'cup_push';
        if (step === 'cuff_pinch') {
          rotateBone('upperarm_r', -0.35);
          rotateBone('lowerarm_r', -0.65);
        } else if (step === 'cup_push') {
          rotateBone('upperarm_r', -0.55);
          rotateBone('lowerarm_r', -0.25);
        } else {
          rotateBone('upperarm_l', -0.48);
          rotateBone('upperarm_r', -0.48);
        }
        break;
      }
      case 'CAST_Oren_Saye': {
        if (perfState.lost) {
          activeGesture = 'slow_release_loss';
          rotateBone('upperarm_l', -0.25);
          rotateBone('upperarm_r', -0.25);
          rotateBone('head', 0.14);
        } else if (perfState.promising) {
          activeGesture = 'smooth_tie';
          rotateBone('upperarm_r', -0.52);
          rotateBone('lowerarm_r', -0.82);
        } else {
          activeGesture = 'press_seal';
          rotateBone('upperarm_l', -0.45, 0, 0.18);
          rotateBone('upperarm_r', -0.45, 0, -0.18);
        }
        break;
      }
      case 'CAST_Bo_Ender': {
        activeGesture = perfState.action ?? 'brake_check';
        if (activeGesture === 'brake_check') {
          rotateBone('upperarm_l', -0.58);
          rotateBone('lowerarm_l', -0.22);
        } else {
          rotateBone('upperarm_r', -0.45);
          rotateBone('lowerarm_r', -0.35 - 0.2 * Math.sin(phase * 1.8));
        }
        break;
      }
      case 'CAST_Min_Roe': {
        activeGesture = 'unplug_shield_notes';
        rotateBone('upperarm_r', -0.62);
        rotateBone('upperarm_l', -0.36, 0, 0.26);
        rotateBone('lowerarm_l', -0.78);
        break;
      }
      case 'CAST_Deni_Vale': {
        parts.copper_stitch.material.emissiveIntensity = profile.copperGlint;
        activeGesture = spec.gestures[Math.floor(seconds * 0.4) % 3];
        if (activeGesture === 'tip_head_receiver') rotateBone('head', 0.04, 0.18, 0.2);
        else if (activeGesture === 'rub_crown') rotateBone('upperarm_r', -1.25);
        else rotateBone('lowerarm_l', -0.55);
        break;
      }
      case 'CAST_Nara_Pham': {
        if (perfState.refusing) {
          activeGesture = 'turn_bowl_over';
          parts.bowl.rotation.x = 0;
        } else {
          activeGesture = 'spoon_tap_rim';
          parts.bowl.rotation.x = Math.PI;
          rotateBone('upperarm_r', -0.32 - 0.14 * Math.abs(Math.sin(phase * 0.9)));
        }
        break;
      }
      case 'CAST_Rafi_Pell': {
        if (perfState.loadDescending) {
          activeGesture = 'lock_knees';
          rotateBone('thigh_l', 0.06);
          rotateBone('thigh_r', 0.06);
        } else {
          activeGesture = 'draw_slope_air';
          rotateBone('upperarm_r', -0.65, 0, 0.15 * Math.sin(phase * 0.6));
          rotateBone('index_01_r', -0.2);
        }
        break;
      }
      case 'WITNESS_Ota_Fen':
        activeGesture = spec.gestures[Math.floor(seconds * 0.35) % 3];
        rotateBone('upperarm_l', -0.35);
        rotateBone('upperarm_r', -0.38);
        break;
      case 'WITNESS_Bela_Ilyan':
        activeGesture = spec.gestures[Math.floor(seconds * 0.35) % 2];
        rotateBone('upperarm_l', -0.32);
        rotateBone('upperarm_r', -0.45);
        break;
      case 'WITNESS_Kim_Quill':
        if (perfState.callingDog) {
          activeGesture = 'whistle_crouch_dog';
          if (bones.pelvis) bones.pelvis.node.position.y -= 0.24;
          rotateBone('thigh_l', -0.55);
          rotateBone('thigh_r', -0.55);
        } else {
          activeGesture = 'sketch_pencil_side';
          rotateBone('upperarm_l', -0.44);
          rotateBone('upperarm_r', -0.4 + 0.1 * Math.sin(phase));
        }
        break;
      case 'WITNESS_Sal_Mendel':
        activeGesture = 'hover_red_key';
        rotateBone('upperarm_l', -0.42);
        rotateBone('upperarm_r', -0.48);
        rotateBone('index_01_r', 0.12 * Math.sin(phase * 0.7));
        break;
      case 'WITNESS_Pavel_Din':
        activeGesture = spec.gestures[Math.floor(seconds * 0.4) % 2];
        rotateBone('upperarm_r', activeGesture === 'retract_stamp' ? -0.3 : -0.56);
        break;
      case 'WITNESS_Mira_Kale': {
        activeGesture = speaking ? 'teach_stop_palms_still' : 'wheezing_laugh_shoulders';
        if (activeGesture === 'wheezing_laugh_shoulders') {
          const lift = 0.08 * Math.abs(Math.sin(phase * 2.1));
          rotateBone('clavicle_l', 0, 0, lift);
          rotateBone('clavicle_r', 0, 0, -lift);
        } else {
          rotateBone('upperarm_l', -0.62);
          rotateBone('upperarm_r', -0.62);
        }
        break;
      }
      case 'WITNESS_Yara_Severn':
        activeGesture = 'inspect_wax_light';
        rotateBone('upperarm_r', -0.78);
        rotateBone('head', -0.14);
        break;
      case 'WITNESS_Vik_Leto':
        activeGesture = spec.gestures[Math.floor(seconds * 0.4) % 2];
        rotateBone('upperarm_l', -0.38);
        rotateBone('upperarm_r', activeGesture === 'offer_cup' ? -0.58 : -0.36);
        break;
      case 'WITNESS_Eda_Noll':
        activeGesture = 'look_shoes_first';
        rotateBone('head', 0.24 - 0.14 * Math.sin(phase * 0.5));
        rotateBone('upperarm_r', -0.42, 0.1 * Math.sin(phase * 0.9));
        break;
      case 'WITNESS_Yun_Bale':
        activeGesture = 'sight_sticks';
        rotateBone('upperarm_l', -0.48);
        rotateBone('upperarm_r', -0.52);
        rotateBone('head', -0.05, 0.12);
        break;
      case 'WITNESS_Tavi_Moss':
        activeGesture = spec.gestures[Math.floor(seconds * 0.4) % 3];
        rotateBone('upperarm_l', -0.42);
        rotateBone('upperarm_r', -0.46);
        break;
      default:
        break;
    }

    state.activeGesture = activeGesture;
    model.userData.castPerf = inspect();
  };

  function inspect() {
    return {
      ...state,
      heightCm: spec.heightCm,
      brief: spec.brief,
      attachedProps: Object.keys(parts),
      clipsPresent: clips.map((c) => c.name),
      profile: LIGHTING_PROFILES[state.lighting] ?? LIGHTING_PROFILES.daylight,
    };
  }

  model.userData.castPerf = inspect();
  update(0, false, 0, { mode: state.mode, lighting: state.lighting, lowDetail: state.lowDetail });

  return {
    id,
    spec,
    parts,
    update,
    inspect,
    setLowDetail(flag) {
      state.lowDetail = !!flag;
      state.lensMode = applyLensFallback(model, id, state.lowDetail);
      model.userData.castPerf = inspect();
      return state.lensMode;
    },
    dispose() {
      mixer.stopAllAction();
      mixer.uncacheRoot(model);
      for (const mesh of Object.values(parts)) {
        mesh.removeFromParent();
        mesh.geometry?.dispose?.();
        mesh.material?.dispose?.();
      }
    },
  };
}
