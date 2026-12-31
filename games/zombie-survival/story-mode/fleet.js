import { DataTexture, LinearFilter, Mesh, MeshBasicMaterial, PlaneGeometry, Box3, Group, BoxGeometry, Color, InstancedMesh, Matrix4, MeshStandardMaterial } from "three";

// P6 exports retain the horizontal offsets of the vehicle lineup.
export function centerVehicle(model) {
  const root = new Group();
  const bounds = new Box3().setFromObject(model, true);
  model.position.x -= (bounds.min.x + bounds.max.x) / 2;
  root.add(model);
  return root;
}

// Each parked model keeps its own rest orientation and odometer, even off camera.
export function bindWheels(car, index = 0) {
  const wheels = [];
  car.traverse((node) => {
    if (node.isBone && node.name.startsWith('Wheel_'))
      wheels.push([node, node.quaternion.clone()]);
  });
  if (!wheels.length && index > 0) return rigidWheels(car, axles[index]);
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
  // Recessed panel lines, weather seals and hardware visible from the chase camera.
  const van = name === 'van', tail = van ? -2.29 : -2.47;
  const rubber = 0x141a1d, reflector = 0xffb75a;
  const plateY = van ? .91 : .76;
  bar(0,plateY,tail-.02,.55,.16,.04,rubber);
  bar(0,plateY,tail-.045,.48,.112,.018,0xc3b891);
  bar(0,van ? 1.14 : 1.09,tail-.02,.32,.09,.06,iron);
  bar(0,van ? 1.15 : 1.10,tail-.054,.21,.024,.018,zinc);
  for (const side of [-1,1]) {
    const lamp = side*(van ? .80 : .83);
    bar(lamp,.98,tail+.009,.21,.39,.018,rubber);
    bar(lamp,1.09,tail-(van ? .039 : .056),.143,.065,.018,reflector);
    bar(lamp,.90,tail-(van ? .039 : .056),.143,.045,.018,0xe7e6d8);
    const x = side*(van ? .976 : .946);
    const door = van ? .26 : -.405;
    bar(x,1.26,door,.018,van ? 1.48 : 1.18,.02,rubber);
    bar(x,1.05,door+.21,.064,.047,.20,iron);
    bar(x,.56,.21,.165,.073,1.75,iron);
    bar(x,.604,.21,.17,.016,1.55,zinc);
    if (van) {
      bar(side*.44,1.61,tail,.81,.76,.035,rubber);
      bar(side*.44,1.61,tail-.021,.746,.69,.023,0x243541);
      for (const y of [.75,1.39,1.91]) bar(side*.874,y,tail-.025,.12,.061,.057,zinc);
      for (const y of [1.36,1.89]) bar(x,y,-1.01,.024,.021,2.28,iron);
      bar(x,1.62,-2.14,.024,.54,.024,iron);
    } else {
      bar(side*.717,.963,tail,.016,.52,.024,rubber);
      bar(side*.449,.975,tail,.47,.032,.037,0x913f1e);
    }
  }
  if (van) {
    bar(0,1.43,tail,.022,1.45,.032,rubber);
    bar(0,.56,tail,2.01,.20,.20,iron);
    bar(0,2.126,tail,.42,.052,.042,0xba3023);
  } else {
    bar(0,1.236,tail,1.89,.046,.075,iron);
    bar(0,.56,tail,1.94,.14,.16,zinc);
    bar(0,1.54,-.495,1.54,.51,.031,0x1d3038);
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

// P6 body-space measurements in metres. Local +Z is the nose.
export const axles = [
  {track:.75, front:1.26, rear:-1.30, radius:.315},
  {track:.88, front:1.62, rear:-1.48, radius:.36},
  {track:.92, front:1.68, rear:-1.52, radius:.40},
];

export function parkVehicle(car, v, axle, height, deck = 0) {
  const {track,front,rear} = axle;
  const s = Math.sin(v.yaw), c = Math.cos(v.yaw);
  const sample = (x,z) => height(v.x - c*x + s*z, v.z + s*x + c*z);
  const fl = sample(-track,front), fr = sample(track,front);
  const rl = sample(-track,rear), rr = sample(track,rear);
  const rise = (fl + fr - rl - rr) / (2*(front-rear));
  const bank = (fr + rr - fl - rl) / (4*track);
  car.rotation.set(-Math.atan(rise), Math.PI-v.yaw, Math.atan(bank), 'YXZ');
  car.position.set(v.x, (fl+fr+rl+rr)/4 - rise*(front+rear)/2 + deck + .006, -v.z);
}

// The van and pickup are single static exports. Rotate only tread, rims and
// hub fasteners about their axles, retaining the original material batches.
function rigidWheels(car, axle) {
  const parts = [];
  const {track, front, rear, radius} = axle;
  car.traverse(node => {
    if (!node.isMesh || node.isInstancedMesh) return;
    const name = node.material.name;
    const limit = /FleetTire/.test(name) ? radius+.03 :
      /FleetSteel/.test(name) ? radius*.6 : /FleetTrim/.test(name) ? radius*.36 : 0;
    if (!limit) return;
    const {position:p, normal:n} = node.geometry.attributes;
    const vertices = [];
    for (let i=0; i<p.count; i++) {
      const z = p.getZ(i)>0 ? front : rear;
      const dy = p.getY(i)-radius, dz = p.getZ(i)-z;
      if (Math.abs(Math.abs(p.getX(i))-track) > .14 || Math.hypot(dy,dz)>limit) continue;
      // Trim also contains the chassis plate, whose edges sit inboard.
      if (/FleetTrim/.test(name) && Math.abs(p.getX(i)) < track+.04) continue;
      vertices.push([i,z,dy,dz,n.getY(i),n.getZ(i)]);
    }
    if (vertices.length) parts.push({p,n,vertices});
  });
  let last;
  return km => {
    if (km === last) return;
    last = km;
    const angle = km*1000/radius;
    const c = Math.cos(angle), s = Math.sin(angle);
    for (const {p,n,vertices} of parts) {
      for (const [i,z,y0,z0,ny,nz] of vertices) {
        p.setY(i,radius+c*y0-s*z0);
        p.setZ(i,z+s*y0+c*z0);
        n.setY(i,c*ny-s*nz);
        n.setZ(i,s*ny+c*nz);
      }
      p.needsUpdate = n.needsUpdate = true;
    }
  };
}

// Soft contact occlusion remains under the sill even outside the shadow cascades.
export function contactShadow(car, index) {
  const {track,front,rear} = axles[index];
  const width = track*2 + 1.28, length = front-rear + 3.3;
  const data = new Uint8Array(64*128*4);
  for (let i=0; i<64*128; i++) {
    const x = Math.abs(((i%64+.5)/64-.5)*width);
    const z = (.5-(Math.floor(i/64)+.5)/128)*length;
    const edge = Math.max(x-track+.13,Math.abs(z)-(length/2-1.23),0);
    const tire = ((x-track)/.24)**2 + ((z-(z>0?front:rear))/.38)**2;
    data[i*4+3] = 255*Math.min(.88,.54*Math.exp(-7*edge*edge)+.48*Math.exp(-tire));
  }
  const map = new DataTexture(data,64,128);
  map.magFilter = map.minFilter = LinearFilter;
  map.needsUpdate = true;
  const patch = new Mesh(new PlaneGeometry(width,length),
    new MeshBasicMaterial({map,transparent:true,depthWrite:false}));
  patch.rotation.x = -Math.PI/2;
  patch.position.y = .046;
  patch.renderOrder = 1;
  car.add(patch);
}
