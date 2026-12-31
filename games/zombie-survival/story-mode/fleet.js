import { Box3, Group, BoxGeometry, Color, InstancedMesh, Matrix4, MeshStandardMaterial } from "three";

// P6 exports retain the horizontal offsets of the vehicle lineup.
export function centerVehicle(model) {
  const root = new Group();
  const bounds = new Box3().setFromObject(model, true);
  model.position.x -= (bounds.min.x + bounds.max.x) / 2;
  root.add(model);
  return root;
}

// Each parked model keeps its own rest orientation and odometer, even off camera.
export function bindWheels(car) {
  const wheels = [];
  car.traverse((node) => {
    if (node.isBone && node.name.startsWith('Wheel_'))
      wheels.push([node, node.quaternion.clone()]);
  });
  return (km) => {
    const radians = (km * 1000) / 0.315;
    for (const [bone, rest] of wheels) {
      bone.quaternion.copy(rest);
      bone.rotateY(radians);
    }
  };
}

// Attach equipment in the P6 body's local frame, before lineup centering.
// Batch all bars and fasteners into one draw call per vehicle.
export function fitEquipment(model, name) {
  const body = model.getObjectByName({
    van: 'ART20_utility_van_LOD0',
    pickup: 'ART20_service_pickup_LOD0',
  }[name]);
  if (!body) return;
  const bars = [];
  const zinc = 0x9fa9a8, iron = 0x30383b, strap = 0xbf5825;
  function bar(x,y,z,w,h,d,color) {
    bars.push([new Matrix4().makeScale(w,h,d).setPosition(x,y,z), new Color(color)]);
  }
  if (name === 'van') {
    // Ladder, rubber end caps and two tie-downs over the existing roof rails.
    for (const z of [-1.64,.83]) {
      for (const x of [-.76,.76]) bar(x,2.29,z,.09,.16,.12,iron);
      bar(0,2.38,z,1.72,.05,.09,iron);
      bar(.29,2.497,z,.68,.015,.065,strap);
      for (const x of [-.04,.62]) bar(x,2.43,z,.018,.14,.065,strap);
    }
    for (const x of [.015,.565]) {
      bar(x,2.447,-.4,.055,.085,3.55,zinc);
      for (const z of [-2.16,1.36]) bar(x,2.447,z,.065,.095,.075,iron);
    }
    for (let i=0;i<12;i++) bar(.29,2.445,-2.05+i*.30,.55,.034,.04,zinc);
  } else {
    // Leave the beacon and cargo clear, with a grille behind the cab.
    for (const x of [-.9,.9]) {
      bar(x,1.385,-1.45,.05,.05,1.93,iron);
      for (const z of [-2.36,-1.48,-.54]) bar(x,1.29,z,.06,.22,.06,zinc);
      bar(x,1.65,-.54,.06,.54,.06,iron);
    }
    bar(0,1.91,-.54,1.86,.05,.06,iron);
    for (const x of [-.49,.49]) {
      bar(x,1.4,-.54,.8,.04,.04,iron);
      for (let i=0;i<6;i++) bar(x-.30+i*.12,1.65,-.54,.022,.5,.025,iron);
    }
  }
  const mesh = new InstancedMesh(new BoxGeometry(),
    new MeshStandardMaterial({metalness:.56,roughness:.47}), bars.length);
  mesh.name = name === 'van' ? 'RoofLadder' : 'BedGuard';
  bars.forEach(([matrix,color],i) => {
    mesh.setMatrixAt(i,matrix);
    mesh.setColorAt(i,color);
  });
  mesh.castShadow = mesh.receiveShadow = true;
  body.add(mesh);
}
