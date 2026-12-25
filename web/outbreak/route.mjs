// Metres, measured at the restored West Road spawn. Keep art and physics in sync.
export const clinic = { x: -41, z: 41, doors: [36, 46] };
export const puddle = { x: -54, z: 28, rx: 1.6, rz: 0.85 };
export function room({ x, z }) {
  return Math.abs(x - clinic.x) < 6 && Math.abs(z - clinic.z) < 5;
}
export function floor(p) {
  if (room(p)) return "tile";
  if (
    ((p.x - puddle.x) / puddle.rx) ** 2 + ((p.z - puddle.z) / puddle.rz) ** 2 <=
    1
  )
    return "wet";
  return [-56, 0, 56].some(
    (n) => Math.min(Math.abs(p.x - n), Math.abs(p.z - n)) < 5.5,
  )
    ? "asphalt"
    : "gravel";
}
export function frames(nav) {
  for (const z of clinic.doors) {
    for (const side of [-1, 1])
      nav.add(clinic.x + side * 1.04, z, 0.14, 0.44, 2.64, 0, "metal");
    nav.add(clinic.x, z, 2.2, 0.43, 2.65, 2.53, "metal");
  }
}

export function shelter({ x, z }) {
  return Math.min(
    1,
    Math.max(0, 6 - Math.abs(z - clinic.z)),
    Math.max(0, 7 - Math.abs(x - clinic.x)),
  );
}
