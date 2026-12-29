import { Box3, Group } from "three";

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
