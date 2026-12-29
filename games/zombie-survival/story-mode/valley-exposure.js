import { climate, shelter } from './lighting-p01.js';

export function exposureAt(world, player, seconds, eye, smoke, driving) {
  const depth = world.water.depth(player.x, player.z);
  const submerged = !driving && depth > eye;
  const exposed = !driving && !submerged && climate(seconds).rain >= 0.55 &&
    !shelter(world.sites, player.x, player.z);
  const coughing = !!smoke && Math.hypot(player.x - smoke.x, player.z - smoke.z) < 4;
  return { submerged, exposed, coughing };
}
