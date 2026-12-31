import { reloadPose } from './field-motion.js';
import * as T from 'three';

// Bake just the olive field support arm out of the P2 lineup in bind pose.
// Keep the palm as origin, with the forearm trailing down and left of the magazine.
export function supportArm(source) {
  source.updateMatrixWorld(true);
  const point = name => source.getObjectByName(name).getWorldPosition(new T.Vector3());
  const wrist = point('hand_l');
  const palm = wrist.clone().lerp(point('middle_01_l'), 0.64);
  const centre = (wrist.x + point('hand_r').x) / 2;
  const rotation = new T.Quaternion().setFromUnitVectors(
    point('lowerarm_l').sub(wrist).normalize(), new T.Vector3(-0.72, -0.45, 0.54).normalize(),
  );
  const arm = new T.Group();
  source.traverse(mesh => {
    if (!mesh.isSkinnedMesh) return;
    const geo = mesh.geometry.clone();
    const pos = geo.attributes.position;
    const vertices = [];
    for (let i = 0; i < pos.count; i++) {
      const v = mesh.getVertexPosition(i, new T.Vector3()).applyMatrix4(mesh.matrixWorld);
      vertices.push(v);
    }
    const indices = [];
    for (let i = 0; i < geo.index.count; i += 3) {
      const face = [0, 1, 2].map(j => geo.index.getX(i + j));
      if (face.every(j => vertices[j].x > centre)) indices.push(...face);
    }
    if (!indices.length) return;
    // Compact the retained triangles so bounding boxes exclude the other arm.
    geo.setIndex(indices);
    const baked = geo.toNonIndexed();
    indices.forEach((index, i) => {
      const v = vertices[index].clone().sub(palm).applyQuaternion(rotation);
      baked.attributes.position.setXYZ(i, v.x, v.y, v.z);
    });
    baked.deleteAttribute('skinWeight');
    baked.deleteAttribute('skinIndex');
    baked.computeVertexNormals();
    const part = new T.Mesh(baked, mesh.material);
    part.name = mesh.name.startsWith('male_casualsuit') ? 'Sleeve' : 'Glove';
    arm.add(part);
  });
  return arm;
}

export function seatArm(arm, rifle, reload, duration = 96, castKick = 0, pose = reloadPose(reload,duration)) {
  const socket = rifle.getObjectByName('ART02_AR30_Socket_SupportGripSocket') ??
    rifle.getObjectByName('SupportSocket');
  arm.visible = !!socket;
  if (!socket) return;
  const { reach, seat, catchBolt } = pose;
  socket.getWorldPosition(arm.position);
  rifle.getWorldQuaternion(arm.quaternion);
  arm.position.add(new T.Vector3(
    -.038 - pose.tilt*.028 - reach*.11 - catchBolt*.075 - castKick*.14,
    -.032 - reach*.14 + seat*.045 + catchBolt*.06 + castKick*.13,
    reach*.19 + catchBolt*.12 - castKick*.09,
  ).applyQuaternion(arm.quaternion));
  // Follow the animated feed instead of leaving the palm behind when the
  // magazine travels away from its rest socket. These rigs use different pivots.
  if (reach > 0) {
    const pistol = rifle.getObjectByName('service_pistol_magazine_loaded');
    const magazine = pistol ?? (socket.name.startsWith('ART02_') && rifle.getObjectByName('Magazine'));
    if (magazine) {
      const target = magazine.getWorldPosition(new T.Vector3());
      const palmOffset = pistol ? new T.Vector3(-.029,-.018,0) : new T.Vector3(-.062,-.092,-.042);
      target.add(palmOffset.applyQuaternion(arm.quaternion));
      arm.position.lerp(target,reach);
    }
  }
  arm.rotateZ(.16*reach - .12*catchBolt + .24*castKick);
}
