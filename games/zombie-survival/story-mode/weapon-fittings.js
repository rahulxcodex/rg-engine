import * as T from 'three';

export const fittings = {
  G1: ['ic62_rainline_r18', 'Rainline · test copper pointer'],
  H3: ['ic63_kiln_bell_k4', 'Kiln Bell · test catch'],
  B2: ['ic64_snowglass_s3', 'Snowglass · fold felt leaf'],
};

// Attach to the weapon root, keeping the optic axis and authored feed tracks free.
export function restoreFinish(model) {
  // The Blender procedural colours export as white in GLTF. Restore the source palette.
  const palette = {
    Mat_DarkBlueSteel: 0x303b42, Mat_ParkedSteel: 0x1e252a, Mat_WornEnamel: 0xd4c8a7,
    Mat_OchreService: 0xcf782e, Mat_CeramicBlue: 0x3a6e90, Mat_CeramicBlack: 0x171b1f,
    Mat_ClothTan: 0xb59b74, Mat_Rubber: 0x202326, Mat_Brass: 0xbd9a50, Mat_CopperPointer: 0xc97542,
  };
  let pointer;
  model.traverse(node => {
    const material = node.material;
    if (!material || !palette[material.name]) return;
    if (!material.map) material.color.setHex(palette[material.name]);
    if (material.name === 'Mat_CopperPointer') pointer = node;
  });
  return pointer;
}

export function fitMechanism(model, id) {
  const pointer = restoreFinish(model);
  const pivot = new T.Group();
  pivot.name = { G1: 'CopperPointer', H3: 'CatchingWeight', B2: 'FeltLeaf' }[id];
  model.add(pivot);
  const brass = new T.MeshStandardMaterial({ color: 0xc48244, metalness: 0.63, roughness: 0.32 });
  const hinge = new T.Mesh(new T.CylinderGeometry(0.007, 0.007, 0.014, 16), brass);
  hinge.rotation.z = Math.PI / 2;
  pivot.add(hinge);
  const piece = (w, h, d, y, z, material) => {
    const part = new T.Mesh(new T.BoxGeometry(w, h, d), material);
    part.position.set(0, y, z);
    pivot.add(part);
  };
  if (id === 'G1') {
    // Original Knock reader hinge from phase1_rainline_benchmark.py, converted to Y up.
    pivot.position.set(-0.0425, 0.074, -0.122);
    pivot.remove(hinge);
    if (!pointer) throw Error('Missing Rainline copper pointer');
    pivot.attach(pointer);
  } else if (id === 'B2') {
    pivot.position.set(-0.037, 0.068, 0.081);
    piece(0.008, 0.048, 0.065, 0.024, 0, new T.MeshStandardMaterial({ color: 0x708467, roughness: 1 }));
  } else {
    pivot.position.set(-0.066, 0.065, -0.11);
    piece(0.007, 0.062, 0.009, -0.031, 0, brass);
    piece(0.022, 0.026, 0.036, -0.062, 0, brass);
  }
  return ({ markAngle = 0, hush = false, caught = false, shotTicks = Infinity }) => {
    const pulse = Math.max(0, 1 - Math.abs(shotTicks - 2) / 2, 1 - Math.abs(shotTicks - 9) / 2);
    pivot.rotation.x = id === 'G1' ? T.MathUtils.clamp(markAngle, -0.8, 0.8) + pulse * 0.16
      : id === 'H3' ? (caught ? 0.85 : 0) : (hush ? -Math.PI / 2 : 0);
  };
}

// A local inspection exercises each fitting without granting inventory or spending charge.
export function inspectFitting(load, scene) {
  const models = new Map();
  let current;
  return (inspection, tick) => {
    const age = tick - inspection?.start;
    const id = age >= 0 && age < 270 ? inspection.id : null;
    if (current && current.id !== id) {
      scene.remove(current.model);
      current = null;
    }
    if (!id) return false;
    if (!models.has(id)) {
      models.set(id, null);
      load(fittings[id][0]).then(model => {
        models.set(id, { id, model, pose: fitMechanism(model, id) });
      }).catch(error => { models.delete(id); console.warn(error); });
    }
    current = models.get(id);
    if (!current) return false;
    const { model, pose } = current;
    if (!model.parent) scene.add(model);
    model.rotation.set(0.12, 1.18 + 0.14 * Math.sin(age / 40), -0.19);
    model.position.set(id === 'B2' ? 0.24 : 0.1, -0.08, -0.95);
    const engaged = age > 35 && age < 215;
    pose({ markAngle: engaged ? 0.6 : 0, hush: engaged, caught: engaged, shotTicks: age - 50 });
    return true;
  };
}
