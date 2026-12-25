// Reload time comes exclusively from the Rust adapter, in simulation ticks.
export const marks = [0, 20, 42, 67, 87];
export const cueAt = (left) => marks.indexOf(87 - left);
const smooth = (x) => {
  const t = Math.min(1, Math.max(0, x));
  return t * t * (3 - 2 * t);
};
export function pose(gun) {
  const part = (name) => gun.getObjectByName(name);
  const hand = part("Support"),
    home = hand.position.clone(),
    mag = part("Magazine");
  const trigger = part("Trigger"),
    bolt = part("Bolt"),
    finger = part("Grip0");
  const fingers = [0, 1, 2, 3].map((i) => part("Support" + i));
  return (remaining, recoil) => {
    const t = 87 - remaining;
    const grip = smooth(t / 20) - smooth((t - 67) / 20);
    const pull = smooth((t - 20) / 22) - smooth((t - 42) / 25);
    mag.position.set(-0.026 * pull, -0.232 * pull, 0.042 * pull);
    hand.position.copy(home);
    hand.position.x += 0.009 * grip + mag.position.x;
    hand.position.y -= 0.108 * grip - mag.position.y;
    hand.position.z += 0.155 * grip + mag.position.z;
    fingers.forEach((f, i) => (f.rotation.x = grip * (0.16 + i * 0.038)));
    bolt.position.z = 0.058 * recoil;
    trigger.position.z = 0.007 * recoil;
    finger.rotation.x = -0.22 * recoil;
  };
}
export function animate(e, walk, strike) {
  const b = e.bones;
  if (!b) return;
  const hit = e.hit / 13;
  b.Chest.rotation.x = 0.09 + 0.05 * walk - 0.24 * hit + 0.45 * e.stunPose;
  b.Head.rotation.y = 0.12 * walk + 0.32 * hit;
  b.Jaw.rotation.x = 0.1 + 0.28 * strike;
  for (const side of ["Left", "Right"]) {
    const s = side === "Left" ? 1 : -1;
    b[side + "leg"].rotation.x = s * walk * 0.39;
    b[side + "Knee"].rotation.x =
      Math.max(0, s * Math.cos(e.phase)) * 0.49 * e.pace;
    b[side + "arm"].rotation.x =
      -0.87 - s * walk * 0.27 - 0.68 * strike + 0.42 * hit;
    b[side + "Elbow"].rotation.x = -0.29 + 0.2 * strike;
  }
}
